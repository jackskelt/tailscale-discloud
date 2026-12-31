<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { addressList, prefs } from "../lib/prefs.svelte";
  import { describe } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import type { Tunnel } from "../lib/types";
  import { ui } from "../lib/ui.svelte";
  import AddressRows from "./AddressRows.svelte";
  import CopyButton from "./CopyButton.svelte";
  import EngineIcon from "./EngineIcon.svelte";
  import Guide from "./Guide.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  let { tunnel }: { tunnel: Tunnel } = $props();

  const target = $derived(describe(tunnel, store.services, store.templates));
  const node = $derived(store.node ?? store.config);
  const host = $derived(prefs.preferred(node)?.host);
  const health = $derived(store.health(tunnel));
  let formats = $state(false);

  function leave(then: () => void) {
    store.announce(tunnel);
    then();
  }
</script>

<Modal title={t("done.title")} kind="mid" onclose={() => leave(() => ui.close())}>
  <div class="who2">
    <span class="chip"><EngineIcon name={target.template?.icon ?? target.icon} /></span>
    <div class="g"><b>{tunnel.name}</b><span class="facts"><span>{target.label}</span><code>{tunnel.target_host}:{tunnel.target_port}</code></span></div>
    <span class="st {health}" role="status">{t(`state.${health}`)}</span>
  </div>
  {#if host}
    <div class="sect">
      <h3>{t("field.address")}</h3>
      <div class="final big"><code>{host}<b>:{tunnel.local_port}</b></code><CopyButton text="{host}:{tunnel.local_port}" /></div>
      {#if addressList(node).length > 1}
        <button type="button" class="link start" aria-expanded={formats} onclick={() => (formats = !formats)}>{t("done.formats")}</button>
        {#if formats}<AddressRows port={tunnel.local_port} boxed />{/if}
      {/if}
    </div>
    <div class="sect">
      <h3>{t("guide.title")}</h3>
      <Guide template={target.template} {host} port={tunnel.local_port} />
    </div>
  {/if}
  <div class="note"><Icon name="info" /><div class="g">{t("done.tailscale")}</div></div>
  {#snippet footer()}
    <button type="button" class="btn" onclick={() => leave(() => ui.create())}>{t("action.createAnother")}</button>
    <button type="button" class="btn pri" onclick={() => leave(() => ui.close())}>{t("done.finish")}</button>
  {/snippet}
</Modal>
