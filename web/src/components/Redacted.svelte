<script lang="ts">
  let { text }: { text: string } = $props();

  const MARKERS = /((?:tag:)?<(?:redacted|ip|key|url|email|host|mac|secret|quoted|tailnet-name)>)/;
</script>

{#each text.split(MARKERS) as part, index}{#if index % 2}<mark>{part}</mark>{:else}{part}{/if}{/each}
