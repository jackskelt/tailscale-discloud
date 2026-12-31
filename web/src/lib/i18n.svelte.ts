import { storage } from "./storage";
import type { ApiMessage } from "./types";

export interface Language {
  code: string;
  name: string;
}

type Strings = Record<string, string>;

async function load<T>(file: string): Promise<T> {
  const response = await fetch(`/i18n/${file}`);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return response.json();
}

class I18n {
  languages = $state<Language[]>([]);
  code = $state("en");
  #strings = $state.raw<Strings>({});
  #english: Strings = {};

  async init() {
    try {
      this.languages = (await load<{ languages: Language[] }>("index.json")).languages;
      this.#english = await load<Strings>("en.json");
    } catch (error) {
      console.warn("[i18n]", error);
    }
    await this.use(this.#preferred());
  }

  async use(code: string) {
    try {
      this.#strings = code === "en" ? this.#english : await load<Strings>(`${code}.json`);
    } catch (error) {
      console.warn("[i18n]", error);
      this.#strings = this.#english;
      code = "en";
    }
    this.code = code;
    storage.set("lang", code);
    document.documentElement.lang = code;
  }

  #preferred(): string {
    const codes = this.languages.map((language) => language.code);
    const stored = storage.get("lang");
    if (stored && codes.includes(stored)) return stored;
    for (const wanted of navigator.languages) {
      const lower = wanted.toLowerCase();
      const found =
        codes.find((code) => code.toLowerCase() === lower) ??
        codes.find((code) => code.toLowerCase().startsWith(lower.split("-")[0]));
      if (found) return found;
    }
    return "en";
  }

  /** Looks up `key.one` first when the `n` parameter is 1. */
  t = (key: string, params: Record<string, unknown> = {}): string => {
    const singular = params.n === 1 ? `${key}.one` : undefined;
    const text =
      (singular && (this.#strings[singular] ?? this.#english[singular])) ||
      this.#strings[key] ||
      this.#english[key] ||
      key;
    return text.replace(/\{(\w+)\}/g, (all, name) => (name in params ? String(params[name]) : all));
  };

  message = (message: ApiMessage): string => this.t(message.id, message.params);

  ago(since: number, now: number): string {
    const seconds = Math.max(0, Math.round((now - since) / 1000));
    const format = new Intl.RelativeTimeFormat(this.code, { numeric: "auto", style: "short" });
    return seconds < 90 ? format.format(-seconds, "second") : format.format(-Math.round(seconds / 60), "minute");
  }
}

export const i18n = new I18n();
export const t = i18n.t;
