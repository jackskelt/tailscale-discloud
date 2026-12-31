export interface ApiMessage {
  id: string;
  params?: Record<string, unknown>;
}

export interface Tunnel {
  id: string;
  name: string;
  local_port: number;
  target_host: string;
  target_port: number;
  enabled: boolean;
  warning_id?: string;
  service?: string;
}

export type TunnelInput = Omit<Tunnel, "id" | "warning_id" | "enabled"> & { enabled?: boolean };

export type TunnelResponse = Tunnel & { warning?: ApiMessage };

export interface Addresses {
  magicdns_hostname: string;
  dns_name: string;
  ipv4: string;
  ipv6: string;
}

export type Config = Addresses & { version: string; access_restricted: boolean };

export interface ExitNode {
  advertised: boolean;
  approved: boolean;
}

export type Node = Addresses & {
  backend_state: string;
  key_expiry?: string;
  health: string[];
  exit_node: ExitNode;
};

export interface TestResult {
  success: boolean;
  log: string;
  duration_ms: number;
}

export interface Build {
  commit: string;
  executable_sha256: string;
  public_sha256: string;
  target: string;
}

export interface Report {
  version: string;
  build: Build;
  backend_state: string | null;
  health: string[];
  key_expiry: string | null;
  exit_node: ExitNode | null;
  tunnels: { total: number; enabled: number };
  logs: { app: string[]; tailscaled: string[] };
}

export interface DiscloudStatus {
  connected: boolean;
  token_source: "env" | "saved" | null;
  username: string | null;
  plan: string | null;
  panel_app_id: string | null;
  panel_cluster: string | null;
  error: ApiMessage | null;
}

export interface Service {
  kind: "database" | "app";
  id: string;
  name: string;
  cluster: string | null;
  same_cluster: boolean | null;
  hostname: string | null;
  port: number | null;
  engine: string | null;
  language: string | null;
  online: boolean | null;
}

export type Health = "ok" | "warn" | "off" | "checking";
