<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { prefs } from "../lib/prefs.svelte";
  import { describe } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import type { Tunnel } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  let { tunnel }: { tunnel: Tunnel } = $props();

  const host = $derived(prefs.preferred(store.node ?? store.config)?.host);

  let busy = $state(false);

  async function remove() {
    busy = true;
    if (await store.remove(tunnel)) ui.close();
    busy = false;
  }
</script>

<Modal title={t("confirm.title", { name: tunnel.name })} kind="small">
  <div class="meta">{describe(tunnel, store.services, store.templates).label} <code>{tunnel.target_host}:{tunnel.target_port}</code></div>
  <p>{t("confirm.text", { address: host ? `${host}:${tunnel.local_port}` : `:${tunnel.local_port}` })}</p>
  {#snippet footer()}
    <button type="button" class="btn" onclick={() => ui.close()}>{t("confirm.keep")}</button>
    <button type="button" class="btn danger" disabled={busy} onclick={remove}><Icon name="trash" />{t("confirm.remove")}</button>
  {/snippet}
</Modal>
