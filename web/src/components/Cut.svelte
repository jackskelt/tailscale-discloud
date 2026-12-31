<script lang="ts">
  let { text, suffix = "" }: { text: string; suffix?: string } = $props();

  // The port must never be cut. A DNS name is told apart by its start, a VLAN name by its end
  const keep = $derived.by(() => {
    if (text.length <= 18 || text.includes(".")) return 0;
    const dash = text.lastIndexOf("-");
    return dash > 0 ? Math.min(text.length - dash, 12) : 8;
  });
</script>

<span class="cut" title="{text}{suffix}">
  <i>{keep ? text.slice(0, -keep) : text}</i><u>{keep ? text.slice(-keep) : ""}<b>{suffix}</b></u>
</span>
