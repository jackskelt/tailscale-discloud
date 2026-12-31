import { NEW_ISSUE } from "./issue.ts";
import type { TemplateInput } from "./templates";

// The name is free text, so only what clearly names a machine is taken out of it
function redactName(name: string, known: string[]): string {
  let out = name;
  for (const value of [...known].sort((a, b) => b.length - a.length)) {
    if (value.length > 2) out = out.replaceAll(value, "…");
  }
  return out.replace(/\S*@\S*|\b(?:\d{1,3}\.){3}\d{1,3}\b|\b[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}\b/gi, "…");
}

// What a suggestion may carry: placeholders and URL schemes
const SAFE = /(\{(?:host|port|user|database)\}|(?<![\w+.-])[a-z][a-z0-9+.-]*:\/\/)/i;
// Also a flag at the start of a word. `-vz` is two flags, while `-pab` or `-uab` carry a value
const FLAG = /^(--[a-z][a-z0-9-]*|-(?![puhas])[a-z]{2}(?=$|=)|-[a-z])/i;
const PUNCTUATION = ":/@?&=.,;|<>";

// Between two safe parts, only the punctuation that touches them survives
function hide(gap: string, after: boolean, before: boolean): string {
  if ([...gap].every((c) => PUNCTUATION.includes(c))) return gap;
  let start = 0;
  let end = gap.length;
  while (after && PUNCTUATION.includes(gap[start])) start++;
  while (before && PUNCTUATION.includes(gap[end - 1])) end--;
  return `${gap.slice(0, start)}…${gap.slice(end)}`;
}

function redactWord(word: string): string {
  const flag = FLAG.exec(word)?.[0] ?? "";
  // Splitting on a captured pattern puts the safe parts at the odd places
  const parts = word.slice(flag.length).split(SAFE);
  const kept = parts.map((part, i) =>
    i % 2 || !part ? part : hide(part, i > 0 || !!flag, i < parts.length - 1),
  );
  return flag + kept.join("");
}

// An allowlist: the URL reaches GitHub as soon as it is opened, so whatever is not known to be safe is left out
function redact(text: string): string {
  return text.replace(/(["'])(.*?)(\1|$)|[^\s"']+/g, (match, quote, inner: string, end) => {
    if (!quote) return redactWord(match);
    // A quoted value is one value, unless it is written around placeholders
    return quote + (SAFE.test(inner) ? redact(inner) : inner && "…") + end;
  });
}

// The first word of a command says which program it is; variables set before it are values
function redactCommand(command: string): string {
  const [, variables, program, rest] = /^((?:\s*\w+=(?:"[^"]*"|'[^']*'|\S*))*)(\s*(?:[a-z][\w.+-]*(?=\s|$))?)(.*)$/is.exec(command)!;
  return redact(variables) + program + redact(rest);
}

/** A prefilled GitHub issue asking for the template to become a built-in one. */
export function suggestionUrl(template: TemplateInput, known: string[]): string {
  const name = redactName(template.name, known);
  const id = name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  const entry = {
    id,
    name,
    default_port: template.default_port,
    icon: template.icon,
    command: redactCommand(template.command),
    url: redact(template.url),
  };
  const body = `### Template suggestion\n\nPlease add this connection template to the built-in list.\n\n\`\`\`json\n${JSON.stringify(entry, null, 2)}\n\`\`\``;
  return `${NEW_ISSUE}?${new URLSearchParams({ title: `Template suggestion: ${name}`, body, labels: "enhancement" })}`;
}
