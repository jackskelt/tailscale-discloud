<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  let { about, text }: { about: string; text: string } = $props();
</script>

<Popover label={t("help.about", { what: about })} triggerClass="q" align="center" width={260}>
  {#snippet trigger()}<Icon name="help" size={14} />{/snippet}
  {#snippet children()}<p class="tip">{text}</p>{/snippet}
</Popover>
