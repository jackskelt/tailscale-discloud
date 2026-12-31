<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { describe, kindLabel } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import type { Service, Tunnel } from "../lib/types";
  import Cut from "./Cut.svelte";

  /** `tunnel` shows where an existing tunnel leads instead of what Discloud reports. */
  let { service, tunnel }: { service: Service; tunnel?: Tunnel } = $props();

  const stopped = $derived(service.online === false);
  const kind = $derived(tunnel ? describe(tunnel, store.services, store.templates).label : kindLabel(service, store.templates));
  const host = $derived(tunnel?.target_host ?? service.hostname);
  const port = $derived(tunnel?.target_port ?? service.port);
</script>

<span class="facts">
  {#if service.online !== null}
    <span class={["run", { down: stopped }]} title={t(stopped ? "picker.stopped" : "picker.onlineTitle")}>
      <span class={{ sr: !stopped }}>{t(stopped ? "picker.stopped" : "picker.online")}</span>
    </span>
  {/if}
  <span>{kind}</span>
  {#if host}<code><Cut text={host} suffix={port ? `:${port}` : ""} /></code>{/if}
</span>
