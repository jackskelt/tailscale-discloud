import type { Build } from "./types";

/** As written in problem reports. Not translated, since maintainers read them. */
export const buildLines = (build: Build) => [
  `Commit: ${build.commit}`,
  `Executable SHA-256: ${build.executable_sha256}`,
  `Panel files SHA-256: ${build.public_sha256}`,
  `Target: ${build.target}`,
];

const DIRTY = "-dirty";

/** For Settings: abbreviated on screen, copied whole. */
export function buildRows(build: Build) {
  const modified = build.commit.endsWith(DIRTY);
  const commit = modified ? build.commit.slice(0, -DIRTY.length) : build.commit;
  const abbreviate = (hash: string) => (hash.length > 12 ? `${hash.slice(0, 12)}…` : hash);
  return [
    { key: "build.commit", value: build.commit, shown: commit.slice(0, 7), modified },
    { key: "build.binary", value: build.executable_sha256, shown: abbreviate(build.executable_sha256) },
    { key: "build.panel", value: build.public_sha256, shown: abbreviate(build.public_sha256) },
    { key: "build.target", value: build.target, shown: build.target },
  ];
}
