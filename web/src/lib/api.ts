import type { ApiMessage } from "./types";
import { i18n } from "./i18n.svelte";

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly detail?: ApiMessage,
  ) {
    super(detail?.id ?? `HTTP ${status}`);
  }
}

export async function api<T = void>(path: string, method = "GET", body?: unknown): Promise<T> {
  const response = await fetch(`/api${path}`, {
    method,
    headers: body === undefined ? undefined : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (response.status === 204) return undefined as T;
  const data = await response.json().catch(() => null);
  if (!response.ok) throw new ApiError(response.status, data?.error);
  return data as T;
}

export function errorText(error: unknown): string {
  if (error instanceof ApiError) return error.detail ? i18n.message(error.detail) : error.message;
  return i18n.t("down.title");
}
