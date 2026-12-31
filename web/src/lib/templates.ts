import { t } from "./i18n.svelte";

/** Same shape in templates.json and in /api/templates. A `default_port` of 0 means any. */
export interface Template {
  id: string;
  name: string;
  default_port: number;
  icon: string;
  command: string;
  url: string;
}

export type TemplateInput = Omit<Template, "id">;

/** The most user-made templates the panel keeps. */
export const MAX_TEMPLATES = 50;

const TRANSLATED = ["web", "tcp"];

export function templateName(template: Template): string {
  return TRANSLATED.includes(template.id) ? t(`template.${template.id}`) : template.name;
}

const ALIASES: Record<string, string> = { postgres: "postgresql", mongo: "mongodb" };

/** The template id for an engine name as Discloud writes it. */
export function engineId(engine: string): string {
  const name = engine.toLowerCase();
  return ALIASES[name] ?? name;
}

export function fill(text: string, host: string, port: number): string {
  return text.replace(/\{(host|port|user|database)\}/g, (_, key, at: number) => {
    if (key === "port") return String(port);
    if (key !== "host") return t(`command.${key}`);
    // An IPv6 address keeps its brackets only inside a URL or before a port
    const inUrl = "/@".includes(text[at - 1] ?? " ") || text[at + "{host}".length] === ":";
    return inUrl ? host : host.replace(/^\[|\]$/g, "");
  });
}
