<script lang="ts">
  let { checked, label, id, onchange }: { checked: boolean; label: string; id?: string; onchange: () => Promise<unknown> } =
    $props();

  let busy = $state(false);

  // Not `disabled`, which would drop keyboard focus
  async function toggle() {
    if (busy) return;
    busy = true;
    try {
      await onchange();
    } finally {
      busy = false;
    }
  }
</script>

<button type="button" class="sw" {id} role="switch" aria-checked={checked} aria-label={label} aria-busy={busy} onclick={toggle}></button>
