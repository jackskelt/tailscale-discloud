<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { REPO, updates } from "../lib/update.svelte";
  import Icon from "./Icon.svelte";
</script>

<footer class="about">
  {#if store.config}
    <div>
      <span>{t("about.version", { version: store.config.version })}</span>
      <button
        type="button"
        class="link"
        disabled={updates.state === "checking"}
        onclick={() => updates.check(store.config!.version)}
      >
        {t("update.check")}
      </button>
      <span role="status">
        {#if updates.state === "failed"}
          {t("update.failed")}
        {:else if updates.state === "current"}
          {t("update.current")}
        {:else if updates.release}
          <a class="xl" href={updates.release.url} target="_blank" rel="noopener noreferrer">
            {t("update.available", { version: updates.release.latest })}<Icon name="ext" size={14} />
          </a>
        {/if}
      </span>
    </div>
  {/if}
  <p>{t("footer.disclaimer")}</p>
  <a class="xl" href="https://github.com/{REPO}" target="_blank" rel="noopener noreferrer">
    {t("footer.source")}<Icon name="ext" size={14} />
  </a>
</footer>
