import { tick } from "svelte";
import { MediaQuery } from "svelte/reactivity";

export interface Toast {
  id: number;
  text: string;
  kind: "success" | "warn" | "error";
  undo?: () => void;
  /** Id of the tunnel it talks about. */
  about?: string;
}

export type Panel =
  | { view: "detail"; id: string }
  | { view: "new" }
  | { view: "setup"; id?: string; serviceId?: string; templateId?: string }
  | { view: "done"; id: string }
  | { view: "template"; id?: string }
  | { view: "delete"; id: string }
  | { view: "names" }
  | { view: "report" };

/** What the user last did on the choose step, so going back to it loses nothing. */
export interface Picker {
  query: string;
  filter: "all" | "database" | "app";
  tab: "discloud" | "template";
}

export const narrow = new MediaQuery("max-width: 860px");

const routeOf = (hash: string) => (hash === "#/settings" ? "settings" : hash === "#/report" ? "report" : "tunnels");

class Ui {
  toasts = $state<Toast[]>([]);
  panel = $state<Panel | null>(null);
  route = $state(routeOf(location.hash));
  /** The open modal. It makes everything outside itself inert, so the toasts move into it. */
  dialog = $state.raw<HTMLDialogElement | null>(null);
  /** The question the FAQ opened on. It lies over the panel, which stays as it was. */
  faq = $state<number | null>(null);
  picker = $state<Picker>({ query: "", filter: "all", tab: "discloud" });
  /** Set while the pointer or focus is on the toasts, so they do not vanish under the user. */
  held = false;
  #next = 0;
  #opener: Element | null = null;
  #asked: Element | null = null;

  constructor() {
    addEventListener("hashchange", () => {
      this.route = routeOf(location.hash);
      this.faq = null;
      // Set only on the entry the report page was opened from, so going back reopens its panel
      this.panel = history.state?.panel ?? null;
      if (this.panel) history.replaceState(null, "");
    });
  }

  toast(text: string, kind: Toast["kind"] = "success", undo?: () => void, about?: string) {
    const id = this.#next++;
    // News of a tunnel outdates the rest about it, and a repeated message takes the place of the previous one
    const others = this.toasts.filter((toast) => (!about || toast.about !== about) && (toast.text !== text || toast.undo));
    this.toasts = [...others.slice(-2), { id, text, kind, undo, about }];
    const expire = () => (this.held ? setTimeout(expire, 2000) : this.dismiss(id));
    setTimeout(expire, undo || kind !== "success" ? 8000 : 4000);
  }

  forget(about: string) {
    if (this.toasts.some((toast) => toast.about === about)) this.toasts = this.toasts.filter((toast) => toast.about !== about);
  }

  dismiss(id: number) {
    this.held = false;
    this.toasts = this.toasts.filter((toast) => toast.id !== id);
  }

  open(panel: Panel) {
    // On small screens the report is a page with its own history entry, not a dialog
    if (panel.view === "report" && narrow.current) {
      if (this.route !== "report") {
        history.replaceState({ panel: $state.snapshot(this.panel) }, "");
        location.hash = "#/report";
      }
      this.panel = null;
      return;
    }
    // Kept across panel switches, so closing returns to where the first one was opened
    if (!this.panel) this.#opener = document.activeElement;
    this.panel = panel;
  }

  help(question = 0) {
    this.#asked = document.activeElement;
    this.faq = question;
  }

  async closeHelp() {
    this.faq = null;
    await tick();
    if (this.#asked instanceof HTMLElement && this.#asked.isConnected) this.#asked.focus();
  }

  /** Opens the choose step afresh. */
  create(query = "") {
    this.picker = { query, filter: "all", tab: "discloud" };
    this.open({ view: "new" });
  }

  async close() {
    this.panel = null;
    await tick();
    const opener = this.#opener;
    if (!(opener instanceof HTMLElement)) return;
    // A row that changed group was rebuilt under the same id
    (opener.isConnected ? opener : document.getElementById(opener.id))?.focus();
  }
}

export const ui = new Ui();
