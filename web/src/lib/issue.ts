export const NEW_ISSUE = "https://github.com/jackskelt/tailscale-discloud/issues/new";
const MAX_URL = 7000;
const MAX_BODY = 60_000; // GitHub rejects issue bodies over 65536 characters
const MAX_LOG_LINES = 100;
const PASTE_HERE = "_Paste the logs here. The panel copied them to your clipboard._";

export interface ReportText {
  title: string;
  description: string;
  environment: string;
  /** Oldest line first in each source. */
  logs: { tailscaled: string[]; app: string[] };
}

export interface Issue {
  /** The whole report in Markdown. */
  body: string;
  url: string;
  /** What did not fit in the link and has to be pasted into the issue. */
  paste: { kind: "logs" | "all"; text: string } | null;
}

// Code blocks keep GitHub from stripping the redactor's <markers> as HTML
function fenced(text: string): string {
  const longest = Math.max(2, ...(text.match(/`+/g) ?? []).map((run) => run.length));
  const fence = "`".repeat(longest + 1);
  return `${fence}\n${text}\n${fence}`;
}

function logsBlock(lines: string[], omitted: number): string {
  const count = `${lines.length} lines` + (omitted ? `, ${omitted} older lines omitted` : "");
  return `<details>\n<summary>Logs (${count})</summary>\n\n${fenced(lines.join("\n"))}\n\n</details>`;
}

function markdown(description: string, environment: string, logs: string): string {
  return [
    `### What happened\n\n${description || "_Not described._"}`,
    environment && `### Environment\n\n${fenced(environment)}`,
    logs && `### Logs\n\n${logs}`,
  ]
    .filter(Boolean)
    .join("\n\n");
}

/** Newest lines of each source, dropping the oldest until the body fits. */
function recentLogs(text: ReportText): string {
  const sources = Object.entries(text.logs).map(([name, lines]) => lines.slice(-MAX_LOG_LINES).map((line) => `${name}: ${line}`));
  const total = text.logs.tailscaled.length + text.logs.app.length;
  if (!total) return "";
  for (;;) {
    const lines = sources.flat();
    const block = logsBlock(lines, total - lines.length);
    if (!lines.length || markdown(text.description, text.environment, block).length <= MAX_BODY) return block;
    sources.reduce((a, b) => (b.length > a.length ? b : a)).shift();
  }
}

function link(title: string, body: string): string {
  return `${NEW_ISSUE}?${new URLSearchParams({ title, body, labels: "bug" })}`;
}

export function buildIssue(text: ReportText): Issue {
  const logs = recentLogs(text);
  const body = markdown(text.description, text.environment, logs).slice(0, MAX_BODY);
  const whole = link(text.title, body);
  if (whole.length < MAX_URL) return { body, url: whole, paste: null };

  if (logs) {
    const url = link(text.title, markdown(text.description, text.environment, PASTE_HERE));
    if (url.length < MAX_URL) return { body, url, paste: { kind: "logs", text: logs } };
  }

  // By code point, so a surrogate pair is never split
  const points = Array.from(body);
  let low = 0;
  let high = points.length;
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (link(text.title, points.slice(0, middle).join("")).length < MAX_URL) low = middle;
    else high = middle - 1;
  }
  return { body, url: link(text.title, points.slice(0, low).join("")), paste: { kind: "all", text: body } };
}
