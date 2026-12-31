<script lang="ts">
  import { onMount } from "svelte";
  import Banners from "./components/Banners.svelte";
  import ConfirmDelete from "./components/ConfirmDelete.svelte";
  import Create from "./components/Create.svelte";
  import Done from "./components/Done.svelte";
  import Faq from "./components/Faq.svelte";
  import Fab from "./components/Fab.svelte";
  import Header from "./components/Header.svelte";
  import MobileNav from "./components/MobileNav.svelte";
  import Report from "./components/Report.svelte";
  import SettingsPage from "./components/SettingsPage.svelte";
  import Toasts from "./components/Toasts.svelte";
  import TunnelDetail from "./components/TunnelDetail.svelte";
  import Setup from "./components/Setup.svelte";
  import TemplateEditor from "./components/TemplateEditor.svelte";
  import TunnelsPage from "./components/TunnelsPage.svelte";
  import UpdateModal from "./components/UpdateModal.svelte";
  import VlanNames from "./components/VlanNames.svelte";
  import { store } from "./lib/store.svelte";
  import { narrow, ui } from "./lib/ui.svelte";

  onMount(() => store.start());

  const panel = $derived(ui.panel);
  const tunnel = $derived(panel && "id" in panel ? store.tunnels.find((other) => other.id === panel.id) : undefined);
</script>

<Header />
<main class="wrap">
  <Banners />
  {#if ui.route === "settings"}
    <SettingsPage />
  {:else if ui.route === "report" && narrow.current}
    <Report page />
  {:else}
    <TunnelsPage />
  {/if}
</main>
{#if narrow.current && ui.route === "tunnels" && !ui.toasts.length}<Fab />{/if}
<MobileNav />

{#key panel}
  {#if panel?.view === "detail" && tunnel}
    <TunnelDetail {tunnel} />
  {:else if panel?.view === "delete" && tunnel}
    <ConfirmDelete {tunnel} />
  {:else if panel?.view === "new"}
    <Create />
  {:else if panel?.view === "setup"}
    <Setup id={panel.id} serviceId={panel.serviceId} templateId={panel.templateId} />
  {:else if panel?.view === "done" && tunnel}
    <Done {tunnel} />
  {:else if panel?.view === "template"}
    <TemplateEditor id={panel.id} />
  {:else if panel?.view === "names"}
    <VlanNames />
  {:else if panel?.view === "report"}
    <Report />
  {/if}
{/key}
{#if ui.route === "report" && !narrow.current && !panel}
  <Report onclose={() => (location.hash = "#/")} />
{/if}
{#if ui.faq !== null}<Faq item={ui.faq} />{/if}
<UpdateModal />

<Toasts />
