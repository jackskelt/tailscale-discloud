<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { ui } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";

  let { label = t("action.newTunnel") }: { label?: string } = $props();
</script>

<button type="button" class="btn pri" onclick={() => ui.create()}>
  <Icon name="plus" />{label}
</button>
