<script lang="ts">
  import { copy } from "../lib/clipboard";
  import { t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";

  let { text, what = text, disabled = false }: { text: string; what?: string; disabled?: boolean } = $props();

  let done = $state(false);

  async function run() {
    done = await copy(text);
    if (done) setTimeout(() => (done = false), 1500);
  }
</script>

<button type="button" class="btn icon" aria-label={t("action.copyWhat", { what })} title={t("action.copy")} data-copied={done || undefined} {disabled} onclick={run}>
  <Icon name={done ? "tick" : "copy"} />
</button>
