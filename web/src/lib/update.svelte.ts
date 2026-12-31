import { t } from "./i18n.svelte";
import { storage } from "./storage";
import { isNewer, isPrerelease, newest } from "./version";

// The release workflow sets this, so that a fork's panel announces the fork's own releases
export const REPO: string = import.meta.env.VITE_REPO || "jackskelt/tailscale-discloud";

type Release = { latest: string; url: string };
type GitHubRelease = { tag_name: string; html_url: string; draft: boolean };
/** What was answered about a release; `until` is `null` when it was ignored. */
type Choice = { version: string; until: number | null };

const CHOICE = "updateChoice";
const DAY = 24 * 60 * 60 * 1000;

function choice(): Choice | null {
  try {
    const { version, until } = JSON.parse(storage.get(CHOICE) ?? "null") ?? {};
    return typeof version === "string" && (until === null || Number.isFinite(until)) ? { version, until } : null;
  } catch {
    return null;
  }
}

/** `releases/latest` never returns a pre-release, so someone already on one needs the whole list. */
async function findRelease(current: string): Promise<GitHubRelease | undefined> {
  const beta = isPrerelease(current);
  const response = await fetch(`https://api.github.com/repos/${REPO}/releases${beta ? "" : "/latest"}`);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return beta ? newest(await response.json()) : response.json();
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

  /** What the announcement says to do about the release. */
  get advice(): string {
    const version = this.release?.latest ?? "";
    return isPrerelease(version) ? t("update.prerelease", { version }) : t("update.recommend");
  }

  /** Once per page load; a failure leaves nothing on screen. */
  auto(current: string) {
    if (this.#started) return;
    void this.check(current, true);
  }

  async check(current: string, quiet = false) {
    this.#started = true;
    this.state = "checking";
    try {
      const found = await findRelease(current);
      const newer = !!found && isNewer(current, found.tag_name);
      this.release = newer ? { latest: found.tag_name.replace(/^v/i, ""), url: found.html_url } : null;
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
