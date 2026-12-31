import { engineId, templateName, type Template } from "./templates";
import type { Service, Tunnel } from "./types";

export type IconKind = "db" | "app";

export interface Target {
  icon: IconKind;
  label: string;
  template?: Template;
}

const PORTS: Record<number, string> = { 3306: "mysql", 5432: "postgresql", 6379: "redis", 27017: "mongodb" };

export function serviceFor(services: Service[], host: string): Service | undefined {
  const wanted = host.toLowerCase();
  return services.find((service) => service.hostname?.toLowerCase() === wanted);
}

/** What a tunnel leads to: as chosen, else known from Discloud, else guessed from the usual port. */
export function describe(tunnel: Tunnel, services: Service[], templates: Template[]): Target {
  const service = serviceFor(services, tunnel.target_host);
  const guess = service?.kind === "app" ? "web" : service?.engine ? engineId(service.engine) : PORTS[tunnel.target_port];
  const template = templates.find((other) => other.id === (tunnel.service ?? guess));
  const app = tunnel.service ? tunnel.service === "web" || tunnel.service === "tcp" : service?.kind === "app";
  if (app || !(template || service)) {
    const label = !tunnel.service && service ? "App" : template ? templateName(template) : "TCP";
    return { icon: "app", label, template };
  }
  return { icon: "db", label: template ? templateName(template) : (service?.engine ?? "TCP"), template };
}

const LANGUAGES: Record<string, string> = {
  js: "JavaScript",
  ts: "TypeScript",
  py: "Python",
  php: "PHP",
  go: "Go",
};

export function kindLabel(service: Service, templates: Template[]): string {
  if (service.kind === "app") {
    const language = service.language?.toLowerCase();
    return language ? `App ${LANGUAGES[language] ?? language[0].toUpperCase() + language.slice(1)}` : "App";
  }
  const id = engineId(service.engine ?? "");
  const template = templates.find((other) => other.id === id);
  return template ? templateName(template) : (service.engine ?? "");
}

export function serviceIcon(service: Service): string {
  return service.kind === "app" ? "app" : engineId(service.engine ?? "db");
}

export const fold = (text: string) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();

/** Every word of the query, in any order and with or without accents, has to show up somewhere. */
export function matches(query: string, ...fields: unknown[]): boolean {
  const text = fold(fields.join(" "));
  return fold(query)
    .split(/\s+/)
    .every((word) => text.includes(word));
}

export function serviceMatches(query: string, service: Service, kind: string, tunnel?: Tunnel): boolean {
  const id = query.trim().length >= 6 ? service.id : "";
  const own = tunnel ? [tunnel.name, tunnel.local_port] : [];
  return matches(query, service.name, service.hostname ?? "", service.kind, kind, service.engine ?? "", service.language ?? "", id, ...own);
}

/** Running ones first, then by name. */
export const byReadiness = (a: Service, b: Service) =>
  Number(a.online === false) - Number(b.online === false) || a.name.localeCompare(b.name);

/** The apps the panel could reach, other than itself, by name. */
export const reachableApps = (services: Service[], panel: string | null | undefined) =>
  services
    .filter((service) => service.kind === "app" && service.same_cluster !== false && service.id !== panel)
    .sort((a, b) => a.name.localeCompare(b.name));
