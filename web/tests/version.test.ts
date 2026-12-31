import assert from "node:assert/strict";
import { test } from "node:test";

import { isNewer, newest } from "../src/lib/version.ts";

const releases = (...tags: string[]) => tags.map((tag_name) => ({ tag_name, draft: false }));

test("versions follow semantic versioning order", () => {
  const ordered = [
    "0.3.0-alpha",
    "0.3.0-alpha.1",
    "0.3.0-rc.1",
    "0.3.0-rc.2",
    "0.3.0-rc.10",
    "0.3.0",
    "0.3.1",
    "0.4.0-rc.1",
    "0.10.0",
  ];

  for (const [i, lower] of ordered.entries()) {
    assert.ok(!isNewer(lower, lower), `${lower} is not newer than itself`);
    for (const higher of ordered.slice(i + 1)) {
      assert.ok(isNewer(lower, `v${higher}`), `${higher} is newer than ${lower}`);
      assert.ok(!isNewer(higher, lower), `${lower} is not newer than ${higher}`);
    }
  }
});

test("the highest release is picked, whatever the list order", () => {
  assert.equal(newest(releases("v0.3.0-rc.2", "v0.3.0-rc.10", "v0.3.0-rc.9"))?.tag_name, "v0.3.0-rc.10");
  assert.equal(newest(releases("v0.3.0-rc.2", "v0.3.0", "v0.2.1"))?.tag_name, "v0.3.0");
  assert.equal(newest(releases("v0.3.1", "v0.4.0-rc.1"))?.tag_name, "v0.4.0-rc.1");
});

test("drafts and tags that are not versions are skipped", () => {
  const list = [{ tag_name: "v0.5.0", draft: true }, ...releases("nightly", "v0.4.0")];

  assert.equal(newest(list)?.tag_name, "v0.4.0");
  assert.equal(newest([]), undefined);
});
