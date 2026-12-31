<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { matches } from "../lib/services";
  import { store } from "../lib/store.svelte";
  import { MAX_TEMPLATES, templateName, type Template } from "../lib/templates";
  import { ui } from "../lib/ui.svelte";
  import EngineIcon from "./EngineIcon.svelte";
  import Icon from "./Icon.svelte";

  const SEARCH_FROM = 8;

  let query = $state("");
  const many = $derived(store.custom.length >= SEARCH_FROM);
  const found = (templates: Template[]) =>
    templates.filter((template) => !many || matches(query, templateName(template), template.default_port, template.icon));
  const builtins = $derived(found(store.builtins));
  const custom = $derived(found(store.custom).sort((a, b) => a.name.localeCompare(b.name)));
  const full = $derived(store.custom.length >= MAX_TEMPLATES);
</script>

{#snippet tile(template: Template)}
  <button type="button" class="tile" onclick={() => ui.open({ view: "setup", templateId: template.id })}>
    <EngineIcon name={template.icon} size={24} />
    <span>{templateName(template)}</span>
    <small>{template.default_port ? t("template.onPort", { port: template.default_port }) : t("template.anyPort")}</small>
  </button>
{/snippet}

{#if many}
  <label class="input search pinned">
    <Icon name="search" />
    <span class="sr">{t("template.search")}</span>
    <input type="search" placeholder={t("template.search")} bind:value={query} />
  </label>
{/if}
{#if builtins.length}
  <h3>{t("template.start")}</h3>
  <div class="tiles">
    {#each builtins as template (template.id)}{@render tile(template)}{/each}
  </div>
{/if}
<div class="x-head">
  <h3 class="g">{t("template.yours")}{store.custom.length ? ` (${t("template.count", { n: store.custom.length, max: MAX_TEMPLATES })})` : ""}</h3>
  <button type="button" class="btn" disabled={full} onclick={() => ui.open({ view: "template" })}><Icon name="plus" />{t("template.new")}</button>
</div>
{#if full}<p class="meta">{t("template.full", { max: MAX_TEMPLATES })}</p>{/if}
{#if custom.length}
  <div class="tiles own-list">
    {#each custom as template (template.id)}
      <div class="own">
        {@render tile(template)}
        <button type="button" class="btn icon" aria-label={t("template.editFor", { name: template.name })} onclick={() => ui.open({ view: "template", id: template.id })}>
          <Icon name="edit" size={14} />
        </button>
      </div>
    {/each}
  </div>
{:else if !store.custom.length}
  <p class="meta">{t("template.none")}</p>
{:else if !builtins.length}
  <p class="meta" role="status">{t("template.noMatch", { query: query.trim() })}</p>
{/if}
