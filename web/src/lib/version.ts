/** `v0.3.0-rc.1` as `[[0, 3, 0], ["rc", "1"]]`. */
function parse(version: string): [number[], string[]] {
  const [, core, suffix] = /^v?([^-]*)(?:-(.*))?$/i.exec(version)!;
  return [core.split(".").map(Number), suffix?.split(".") ?? []];
}

const isNumber = (part: string) => /^\d+$/.test(part);

/** Semantic versioning order, without build metadata. */
function compare(a: string, b: string): number {
  const [[coreA, preA], [coreB, preB]] = [parse(a), parse(b)];
  for (let i = 0; i < Math.max(coreA.length, coreB.length); i++) {
    const diff = (coreA[i] ?? 0) - (coreB[i] ?? 0);
    if (diff) return diff;
  }
  // A stable release comes after its pre-releases
  if (!preA.length || !preB.length) return preB.length - preA.length;
  for (let i = 0; i < Math.min(preA.length, preB.length); i++) {
    const [x, y] = [preA[i], preB[i]];
    if (x === y) continue;
    if (isNumber(x) && isNumber(y)) return Number(x) - Number(y);
    // Numbers come before words
    if (isNumber(x) !== isNumber(y)) return isNumber(x) ? -1 : 1;
    return x < y ? -1 : 1;
  }
  return preA.length - preB.length;
}

export const isPrerelease = (version: string) => version.includes("-");

export const isNewer = (current: string, latest: string) => compare(latest, current) > 0;

/** The highest published version, pre-releases included. GitHub lists by date, not by version. */
export function newest<T extends { tag_name: string; draft: boolean }>(releases: T[]): T | undefined {
  return releases
    .filter((release) => !release.draft && /^v?\d+\.\d+\.\d+(-|$)/i.test(release.tag_name))
    .sort((a, b) => compare(b.tag_name, a.tag_name))[0];
}
