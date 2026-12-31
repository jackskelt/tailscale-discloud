<script lang="ts"></script>

<svg width="24" height="24" viewBox="0 0 28 28" aria-hidden="true">
  {#each Array(9) as _, i}
    <circle
      cx={4 + (i % 3) * 10}
      cy={4 + Math.floor(i / 3) * 10}
      r="3.6"
      fill={[3, 4, 5, 7].includes(i) ? "var(--pri)" : "var(--dim)"}
    />
  {/each}
</svg>
