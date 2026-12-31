<script lang="ts">
  import { api } from "../lib/api";
  import { buildLines, buildRows } from "../lib/build";
  import { copy } from "../lib/clipboard";
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import type { Build } from "../lib/types";
  import { REPO, updates } from "../lib/update.svelte";
  import CopyRow from "./CopyRow.svelte";
  import Icon from "./Icon.svelte";

  let build = $state<Build | null>(null);
  void api<Build>("/build").then((found) => (build = found), console.warn);
</script>

{#if store.config}
  <section class="card pad sect version">
    <div class="between">
      <h2>{t("about.version", { version: store.config.version })}</h2>
      <button
        type="button"
        class="btn"
        disabled={updates.state === "checking"}
        onclick={() => updates.check(store.config!.version)}
      >
        <Icon name="refresh" spin={updates.state === "checking"} />{t("update.check")}
      </button>
    </div>
    <div role="status">
      {#if updates.state === "failed"}
        <div class="note warn"><Icon name="alert" /><div class="g">{t("update.failed")}</div></div>
      {:else if updates.state === "current"}
        <span class="tag ok"><Icon name="check" size={14} />{t("update.current")}</span>
      {:else if updates.release}
        <a class="xl" href={updates.release.url} target="_blank" rel="noopener noreferrer">
          {t("update.available", { version: updates.release.latest })}<Icon name="ext" size={14} />
        </a>
      {/if}
    </div>
    {#if build}
      <div class="build">
        {#each buildRows(build) as row (row.key)}
          <CopyRow label={t(row.key)} value={row.value} shown={row.shown} boxed>
            {#if row.modified}<span class="tag warn">{t("build.modified")}</span>{/if}
          </CopyRow>
        {/each}
      </div>
      <button type="button" class="btn" onclick={() => copy(buildLines(build!).join("\n"))}>
        <Icon name="copy" />{t("build.copy")}
      </button>
    {/if}
  </section>
{/if}

<footer class="about">
  <p>{t("footer.disclaimer")}</p>
  <a class="xl" href="https://github.com/{REPO}" target="_blank" rel="noopener noreferrer">
    {t("footer.source")}<Icon name="ext" size={14} />
  </a>
</footer>
