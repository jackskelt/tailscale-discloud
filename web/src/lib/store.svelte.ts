import { SvelteSet } from "svelte/reactivity";
import { api, ApiError, errorText } from "./api";
import { i18n, t } from "./i18n.svelte";
import { byReadiness, serviceFor } from "./services";
import type { Template, TemplateInput } from "./templates";
import { ui } from "./ui.svelte";
import { updates } from "./update.svelte";
import type {
  Config,
  DiscloudStatus,
  Health,
  Node,
  Service,
  TestResult,
  Tunnel,
  TunnelInput,
  TunnelResponse,
} from "./types";

const POLL_MS = 30_000;
const PARALLEL_TESTS = 4;
const PANEL_PORT = 3000;

/** `since` is when the target stopped answering. */
export type Check = TestResult & { at: number; since: number };

const targetKey = (tunnel: Tunnel) => `${tunnel.target_host}:${tunnel.target_port}`;

class Store {
  config = $state<Config | null>(null);
  node = $state<Node | null>(null);
  tunnels = $state<Tunnel[]>([]);
  checks = $state<Record<string, Check>>({});
  discloud = $state<DiscloudStatus | null>(null);
  services = $state<Service[]>([]);
  servicesLoading = $state(true);
  #discloudFailure = $state.raw<unknown>(null);
  discloudError = $derived.by(() => {
    if (this.#discloudFailure) return errorText(this.#discloudFailure);
    return this.discloud?.error ? i18n.message(this.discloud.error) : "";
  });
  builtins = $state<Template[]>([]);
  custom = $state<Template[]>([]);
  templates = $derived([...this.builtins, ...this.custom]);
  /** When the service list on screen was fetched. */
  servicesAt = $state(0);
  loaded = $state(false);
  unreachable = $state(false);
  testingAll = $state(false);
  now = $state(Date.now());

  #writes = 0;
  #running: Promise<void> | null = null;
  /** Targets whose running test should show on screen. */
  #shown = new SvelteSet<string>();
  #polledAt = 0;

  health(tunnel: Tunnel): Health {
    if (!tunnel.enabled) return "off";
    const check = this.checks[targetKey(tunnel)];
    if (!check) return "checking";
    return check.success ? "ok" : "warn";
  }

  check(tunnel: Tunnel): Check | undefined {
    return this.checks[targetKey(tunnel)];
  }

  isTesting(tunnel: Tunnel): boolean {
    const key = targetKey(tunnel);
    return tunnel.enabled && (this.#shown.has(key) || !this.checks[key]);
  }

  #others = $derived(this.services.filter((service) => service.id !== this.discloud?.panel_app_id));

  tunnelFor(service: Service): Tunnel | undefined {
    return this.tunnels.find((tunnel) => serviceFor([service], tunnel.target_host));
  }

  /** Within reach and still without a tunnel. */
  unlinked = $derived(
    this.#others.filter((service) => service.same_cluster !== false && !this.tunnelFor(service)).sort(byReadiness),
  );

  linked = $derived(this.#others.filter((service) => this.tunnelFor(service)).sort(byReadiness));

  elsewhere = $derived(
    this.#others.filter((service) => service.same_cluster === false && !this.tunnelFor(service)).sort(byReadiness),
  );

  lastCheck = $derived(Math.max(0, ...Object.values(this.checks).map((check) => check.at)));

  /** What changes too rarely to be polled. */
  #loadOnce() {
    void api<Config>("/config").then((config) => {
      this.config = config;
      updates.auto(config.version);
    }, console.warn);
    void fetch("/templates.json")
      .then((response) => (response.ok ? response.json() : []))
      .then((templates) => (this.builtins = templates), console.warn);
    void api<Template[]>("/templates").then((templates) => (this.custom = templates), console.warn);
    void this.loadDiscloud();
  }

  start(): () => void {
    this.#loadOnce();
    void this.poll();

    const tick = () => {
      this.now = Date.now();
      if (!document.hidden && this.now - this.#polledAt >= POLL_MS) void this.poll();
    };
    const timer = setInterval(tick, 5000);
    document.addEventListener("visibilitychange", tick);
    return () => {
      clearInterval(timer);
      document.removeEventListener("visibilitychange", tick);
    };
  }

  /** A background round: rows keep their last result while it runs. */
  poll(): Promise<void> {
    this.#running ??= this.#round().finally(() => (this.#running = null));
    return this.#running;
  }

  async testAll() {
    if (this.testingAll) return;
    this.testingAll = true;
    for (const tunnel of this.tunnels) if (tunnel.enabled) this.#shown.add(targetKey(tunnel));
    try {
      await this.#running;
      await this.poll();
    } finally {
      this.#shown.clear();
      this.testingAll = false;
    }
  }

  async #round() {
    this.#polledAt = Date.now();
    await Promise.all([this.loadTunnels(), this.loadNode()]);
    const queue = this.tunnels.filter((tunnel) => tunnel.enabled);
    const worker = async () => {
      for (let next = queue.pop(); next; next = queue.pop()) await this.test(next);
    };
    await Promise.all(Array.from({ length: PARALLEL_TESTS }, worker));
    this.now = Date.now();
  }

  /** The first port from `port` up that neither the panel nor another tunnel listens on. */
  freePort(port: number, id?: string): number {
    const others = this.tunnels.filter((tunnel) => tunnel.id !== id);
    const used = new Set([PANEL_PORT, ...others.map((tunnel) => tunnel.local_port)]);
    while (used.has(port)) port++;
    return port;
  }

  async loadTunnels() {
    try {
      const tunnels = await api<Tunnel[]>("/tunnels");
      // A list read while a change is in flight would undo it on screen
      if (!this.#writes) this.tunnels = tunnels;
      this.loaded = true;
      if (this.unreachable) this.#loadOnce();
      this.unreachable = false;
    } catch (error) {
      this.unreachable = true;
      console.warn(error);
    }
  }

  async loadNode() {
    try {
      this.node = await api<Node>("/node");
    } catch (error) {
      this.node = null;
      console.warn(error);
    }
  }

  async test(tunnel: Tunnel, show = false): Promise<Check | undefined> {
    const key = targetKey(tunnel);
    if (show) this.#shown.add(key);
    try {
      const result = await api<TestResult>("/test", "POST", {
        target_host: tunnel.target_host,
        target_port: tunnel.target_port,
      });
      const at = Date.now();
      const previous = this.checks[key];
      const since = previous && !previous.success ? previous.since : at;
      return (this.checks[key] = { ...result, at, since });
    } catch (error) {
      // The panel did not answer, which says nothing about the target
      console.warn(error);
    } finally {
      this.#shown.delete(key);
    }
  }

  async saveTemplate(input: TemplateInput, id?: string) {
    const saved = await api<Template>(id ? `/templates/${id}` : "/templates", id ? "PUT" : "POST", input);
    this.custom = id ? this.custom.map((other) => (other.id === id ? saved : other)) : [...this.custom, saved];
  }

  async removeTemplate(id: string) {
    await api(`/templates/${id}`, "DELETE");
    this.custom = this.custom.filter((other) => other.id !== id);
  }

  /** `refresh` asks the panel to skip its cache. A failure keeps the list already on screen. */
  async loadDiscloud(refresh = false) {
    this.servicesLoading = true;
    this.#discloudFailure = null;
    try {
      const status = await api<DiscloudStatus>("/discloud/status");
      if (!status.connected && status.error && this.services.length) {
        this.#discloudFailure = new ApiError(502, status.error);
        return;
      }
      // The API mixes cases between apps and databases
      this.discloud = { ...status, panel_cluster: status.panel_cluster?.toUpperCase() ?? null };
      const services = status.connected ? await api<Service[]>(`/discloud/services${refresh ? "?refresh=true" : ""}`) : [];
      this.services = services.map((service) => ({ ...service, cluster: service.cluster?.toUpperCase() ?? null }));
      this.servicesAt = Date.now();
    } catch (error) {
      this.#discloudFailure = error;
    } finally {
      this.servicesLoading = false;
    }
  }

  async #write<T>(run: () => Promise<T>): Promise<T> {
    this.#writes++;
    try {
      return await run();
    } finally {
      this.#writes--;
    }
  }

  #store({ warning, ...tunnel }: TunnelResponse): Tunnel {
    const index = this.tunnels.findIndex((other) => other.id === tunnel.id);
    if (index < 0) this.tunnels.push(tunnel);
    else this.tunnels[index] = tunnel;
    if (warning) ui.toast(i18n.message(warning), "warn");
    return tunnel;
  }

  /** `report` says on screen when the new target does not answer. */
  async save(input: TunnelInput, id?: string, report = true): Promise<Tunnel> {
    const tunnel = await this.#write(async () =>
      this.#store(await api<TunnelResponse>(id ? `/tunnels/${id}` : "/tunnels", id ? "PUT" : "POST", input)),
    );
    if (tunnel.enabled) void this.#verify(tunnel, report);
    return tunnel;
  }

  async #verify(tunnel: Tunnel, report = true) {
    const check = await this.test(tunnel);
    if (report && check && !check.success) {
      const { name, target_host: host, target_port: port } = tunnel;
      ui.toast(t("toast.tunnel.unreachable", { name, host, port }), "warn");
    }
  }

  announce(tunnel: Tunnel) {
    ui.toast(t("toast.tunnel.createdOn", { name: tunnel.name, port: tunnel.local_port }), "success", () => {
      void this.remove(tunnel);
    });
  }

  async toggle(tunnel: Tunnel, undoable = true) {
    try {
      const updated = await this.#write(async () =>
        this.#store(await api<TunnelResponse>(`/tunnels/${tunnel.id}`, "PUT", { enabled: !tunnel.enabled })),
      );
      if (updated.enabled) void this.#verify(updated);
      const key = updated.enabled ? "toast.tunnel.enabled" : "toast.tunnel.disabled";
      ui.toast(t(key, { name: updated.name }), "success", undoable ? () => void this.toggle(updated, false) : undefined);
    } catch (error) {
      ui.toast(t("toast.tunnel.toggleFail", { error: errorText(error) }), "error");
    }
  }

  async remove(tunnel: Tunnel): Promise<boolean> {
    try {
      await this.#write(async () => {
        await api(`/tunnels/${tunnel.id}`, "DELETE");
        this.tunnels = this.tunnels.filter((other) => other.id !== tunnel.id);
      });
      ui.toast(t("toast.tunnel.deleted", { name: tunnel.name }));
      return true;
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) void this.loadTunnels();
      ui.toast(t("toast.tunnel.deleteFail", { error: errorText(error) }), "error");
      return false;
    }
  }
}

export const store = new Store();
