<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { ui } from "../lib/ui.svelte";
  import DiscloudPicker from "./DiscloudPicker.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import TemplatePicker from "./TemplatePicker.svelte";

  const TABS = [
    { id: "discloud", label: "picker.discloud" },
    { id: "template", label: "picker.template" },
  ] as const;
</script>

<Modal title={t("action.newTunnel")} kind="wide" flush>
  <div class="tabs" role="tablist">
    {#each TABS as tab (tab.id)}
      <button type="button" role="tab" aria-selected={ui.picker.tab === tab.id} onclick={() => (ui.picker.tab = tab.id)}>{t(tab.label)}</button>
    {/each}
  </div>
  <div class="pick {ui.picker.tab}">
    <div class="col"><DiscloudPicker /></div>
    <div class="col"><TemplatePicker /></div>
  </div>
  {#snippet footer()}
    <button type="button" class="btn" onclick={() => ui.open({ view: "setup" })}><Icon name="edit" />{t("picker.manual")}</button>
    <span class="sp"></span>
    <button type="button" class="btn" onclick={() => ui.close()}>{t("action.cancel")}</button>
  {/snippet}
</Modal>
