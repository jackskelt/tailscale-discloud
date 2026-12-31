<script lang="ts">
  import { i18n, t } from "../lib/i18n.svelte";
  import { prefs } from "../lib/prefs.svelte";
  import { store } from "../lib/store.svelte";
  import { narrow, ui } from "../lib/ui.svelte";
  import AddressRows from "./AddressRows.svelte";
  import Cut from "./Cut.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import Popover from "./Popover.svelte";
  import UpdateNotice from "./UpdateNotice.svelte";

  const preferred = $derived(prefs.preferred(store.node ?? store.config));
  const prerelease = $derived(store.config?.version.includes("-"));
</script>

{#snippet beta()}
  {#if prerelease}<span class="beta">beta</span>{/if}
{/snippet}

<header class="top">
  <div>
    {#if !narrow.current || !preferred}
      <a class="brand" href="#/" aria-label="Tunnel Manager"><Logo /><span>Tunnel Manager</span></a>
      {@render beta()}
      <UpdateNotice />
    {/if}
    {#if preferred && narrow.current}
      <div class="idbox">
        <Popover
          label={t("address.panel", { kind: preferred.label, host: preferred.host })}
          title={t("address.sheetTitle")}
          triggerClass="btn id"
        >
          {#snippet trigger()}
            <Logo />
            <span><b>Tunnel Manager</b><span class="host"><code><Cut text={preferred.host} /></code><Icon name="down" size={12} /></span></span>
          {/snippet}
          {#snippet children(close)}
            <div class="meta sub">{t("address.tapToCopy")}</div>
            <AddressRows selected={preferred.key} onpick={(address) => prefs.setDisplay(address.key)} ondone={close} />
          {/snippet}
        </Popover>
        <!-- Laid over the title line, so the address button keeps its whole width -->
        <div class="beside">
          <span class="ghost" aria-hidden="true">
            <Logo />
            <span><b>Tunnel Manager</b><span class="host">&nbsp;</span></span>
          </span>
          {@render beta()}
          <UpdateNotice />
        </div>
      </div>
    {:else if preferred}
      <Popover
        label={t("address.panel", { kind: preferred.label, host: preferred.host })}
        triggerClass="btn node"
        align="left"
        width={360}
      >
        {#snippet trigger()}<b>{preferred.label}</b><code><Cut text={preferred.host} /></code><Icon name="down" size={14} />{/snippet}
        {#snippet children()}
          <div class="pt">{t("address.shown")}</div>
          <AddressRows selected={preferred.key} onpick={(address) => prefs.setDisplay(address.key)} />
        {/snippet}
      </Popover>
    {/if}
    <span class="sp"></span>
    <button type="button" class="btn quiet desk" title={t("report.title")} onclick={() => ui.open({ view: "report" })}>
      <Icon name="bug" /><span class="report-t">{t("report.title")}</span>
    </button>
    <Popover label={t("language.selector")} width={220}>
      {#snippet trigger()}<Icon name="globe" /><span class="lang-t">{i18n.code.slice(0, 2).toUpperCase()}</span>{/snippet}
      {#snippet children(close)}
        {#each i18n.languages as language (language.code)}
          <button
            type="button"
            class={["mi", { on: language.code === i18n.code }]}
            aria-pressed={language.code === i18n.code}
            lang={language.code}
            onclick={async () => {
              await i18n.choose(language.code);
              close();
            }}
          >
            <span class="g">{language.name}</span>
          </button>
        {/each}
      {/snippet}
    </Popover>
    <button type="button" class="btn icon" aria-label={t("theme.toggle")} title={t("theme.toggle")} onclick={() => prefs.toggleTheme()}>
      <Icon name={prefs.theme === "dark" ? "moon" : "sun"} />
    </button>
    <a class="btn quiet desk" href="#/settings" title={t("nav.settings")} aria-current={ui.route === "settings" ? "page" : undefined}>
      <Icon name="gear" /><span class="settings-t">{t("nav.settings")}</span>
    </a>
    <button type="button" class="btn icon desk" aria-label={t("faq.title")} title={t("faq.title")} aria-haspopup="dialog" onclick={() => ui.help()}>
      <Icon name="help" size={18} />
    </button>
  </div>
</header>
