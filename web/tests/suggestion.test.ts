import assert from "node:assert/strict";
import { test } from "node:test";

import { suggestionUrl } from "../src/lib/suggestion.ts";

const template = { name: "", default_port: 5432, icon: "database", command: "", url: "" };

function suggested(fields: Partial<typeof template>, known: string[] = []) {
  const link = new URL(suggestionUrl({ ...template, ...fields }, known));
  const body = link.searchParams.get("body")!;
  return JSON.parse(body.split("```json\n")[1].split("\n```")[0]);
}

test("takes known values and machine names out of the template name", () => {
  const { name, id } = suggested({ name: "Ledger on db.example.com 192.0.2.7 of orion" }, ["orion"]);

  assert.equal(name, "Ledger on … … of …");
  assert.equal(id, "ledger-on-of");
});

test("keeps only the program, flags, placeholders and schemes", () => {
  const { command, url } = suggested({
    command: "PGPASSWORD=hunter2 psql -h {host} -p {port} -U admin --dbname=ledger",
    url: "postgresql://admin:hunter2@{host}:{port}/ledger",
  });

  assert.equal(command, "… psql -h {host} -p {port} -U … --dbname=…");
  assert.equal(url, "postgresql://…@{host}:{port}/…");
});

test("treats a quoted text as one value unless it holds placeholders", () => {
  const { command } = suggested({ command: `tool -a "secret words" "{host} secret"` });

  assert.equal(command, `tool -a "…" "{host} …"`);
});
