import { storage } from "./storage";

// The release workflow sets this, so that a fork's panel announces the fork's own releases
export const REPO: string = import.meta.env.VITE_REPO || "jackskelt/tailscale-discloud";

type Release = { latest: string; url: string };
/** What was answered about a release; `until` is `null` when it was ignored. */
type Choice = { version: string; until: number | null };

const CHOICE = "updateChoice";
const DAY = 24 * 60 * 60 * 1000;

const parts = (version: string) => version.replace(/^v/i, "").split("-")[0].split(".").map(Number);

function isNewer(current: string, latest: string): boolean {
  const [a, b] = [parts(current), parts(latest)];
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if ((b[i] ?? 0) !== (a[i] ?? 0)) return (b[i] ?? 0) > (a[i] ?? 0);
  }
  // Someone testing 0.3.0-rc.1 still has to hear about 0.3.0
  return current.includes("-") && !latest.includes("-");
}

function choice(): Choice | null {
  try {
    const { version, until } = JSON.parse(storage.get(CHOICE) ?? "null") ?? {};
    return typeof version === "string" && (until === null || Number.isFinite(until)) ? { version, until } : null;
  } catch {
    return null;
  }
}

/** Whether the answer given earlier still covers this release. A newer one asks again. */
function answered(version: string): boolean {
  const given = choice();
  return !!given && !isNewer(given.version, version) && (given.until === null || Date.now() < given.until);
}

class Updates {
  state = $state<"checking" | "failed" | "current" | "newer" | null>(null);
  /** The latest release, when it is newer than the running version. */
  release = $state<Release | null>(null);
  /** The automatic check found a release that still has to be announced. */
  due = $state(false);
  #started = false;

  /** Once per page load; a failure leaves nothing on screen. */
  auto(current: string) {
    if (this.#started) return;
    void this.check(current, true);
  }

  async check(current: string, quiet = false) {
    this.#started = true;
    this.state = "checking";
    try {
      const response = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`);
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const body: { tag_name: string; html_url: string } = await response.json();
      const newer = isNewer(current, body.tag_name);
      this.release = newer ? { latest: body.tag_name.replace(/^v/i, ""), url: body.html_url } : null;
      this.state = newer ? "newer" : "current";
      if (quiet && this.release) this.due = !answered(this.release.latest);
    } catch (error) {
      console.warn(error);
      this.state = quiet ? null : "failed";
    }
  }

  remind(days: number) {
    this.#answer(Date.now() + days * DAY);
  }

  ignore() {
    this.#answer(null);
  }

  #answer(until: number | null) {
    if (this.release) storage.set(CHOICE, JSON.stringify({ version: this.release.latest, until }));
    this.due = false;
  }
}

export const updates = new Updates();
