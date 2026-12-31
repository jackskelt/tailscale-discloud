<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import { REPO, updates } from "../lib/update.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  const DELAYS = [1, 7, 30];

  let shown = $state(false);

  // It waits for a moment when nothing is open or being typed. The clock of the store makes it look again
  $effect(() => {
    void store.now;
    if (!updates.due || ui.panel || ui.route === "report") shown = false;
    else if (!shown) shown = !document.querySelector("dialog[open], .pop, input:focus, textarea:focus, select:focus");
  });
</script>

{#if shown && updates.release && store.config}
  <Modal title={t("update.available", { version: updates.release.latest })} kind="small" onclose={() => updates.remind(1)}>
    <p><b>{t("update.installed", { version: store.config.version })}</b><br />{t("update.recommend")}</p>
    <a class="xl" href="https://github.com/{REPO}" target="_blank" rel="noopener noreferrer">
      {t("footer.source")}<Icon name="ext" size={14} />
    </a>
    <div class="sect" role="group" aria-labelledby="remind-label">
      <h3 id="remind-label">{t("update.remind")}</h3>
      <div class="pills">
        {#each DELAYS as days (days)}
          <button type="button" class="btn" onclick={() => updates.remind(days)}>{t("update.days", { n: days })}</button>
        {/each}
      </div>
    </div>
    {#snippet footer()}
      <button type="button" class="btn quiet" onclick={() => updates.ignore()}>{t("update.ignore")}</button>
      <span class="sp"></span>
      <a class="btn pri" href={updates.release!.url} target="_blank" rel="noopener noreferrer" onclick={() => updates.remind(1)}>
        <Icon name="ext" />{t("update.release")}
      </a>
    {/snippet}
  </Modal>
{/if}
