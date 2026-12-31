import assert from "node:assert/strict";
import { test } from "node:test";

import { buildIssue, type ReportText } from "../src/lib/issue.ts";

const report = (fields: Partial<ReportText> = {}): ReportText => ({
  title: "Tunnel stops",
  description: "It stops.",
  environment: "Version: 0.3.0",
  logs: { tailscaled: ["magicsock ready"], app: ["tunnel created"] },
  ...fields,
});

test("a short report fits in the link", () => {
  const issue = buildIssue(report());

  assert.equal(issue.paste, null);
  assert.equal(new URL(issue.url).searchParams.get("body"), issue.body);
  assert.match(issue.body, /<summary>Logs \(2 lines\)<\/summary>/);
  assert.match(issue.body, /tailscaled: magicsock ready\napp: tunnel created/);
});

test("logs that do not fit in the link are left to be pasted", () => {
  const app = Array.from({ length: 150 }, (_, i) => `line ${i} ${"x".repeat(100)}`);

  const issue = buildIssue(report({ logs: { tailscaled: [], app } }));

  assert.equal(issue.paste?.kind, "logs");
  assert.match(issue.paste!.text, /100 lines, 50 older lines omitted/);
  assert.ok(issue.url.length < 7000);
  assert.ok(!issue.url.includes("line+149"));
});

test("a description too long for the link is cut and the whole body offered", () => {
  const issue = buildIssue(report({ description: "😀".repeat(3000) }));

  assert.deepEqual(issue.paste, { kind: "all", text: issue.body });
  assert.ok(issue.url.length < 7000);
  assert.ok(new URL(issue.url).searchParams.get("body")!.isWellFormed());
});

test("a fence in the logs does not close the code block", () => {
  const issue = buildIssue(report({ logs: { tailscaled: ["```"], app: [] } }));

  assert.match(issue.body, /````\ntailscaled: ```\n````/);
});
