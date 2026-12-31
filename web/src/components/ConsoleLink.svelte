<script lang="ts">
  import Icon from "./Icon.svelte";

  let { text }: { text: string } = $props();
</script>

<a class="xl" href="https://login.tailscale.com/admin/machines" target="_blank" rel="noopener noreferrer">
  {text}<Icon name="ext" size={14} />
</a>
