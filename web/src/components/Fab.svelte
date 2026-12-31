<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";
</script>

<button
  type="button"
  class={["fab", { neutral: store.loaded && !store.tunnels.length }]}
  disabled={!store.loaded}
  onclick={() => ui.create()}
>
  <Icon name="plus" size={20} />{t("action.newTunnel")}
</button>
