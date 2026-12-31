<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import { ui } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  let { item }: { item: number } = $props();

  // Only the starting point: the user opens and closes the questions from here on
  const first = untrack(() => item);

  const here = $derived(store.discloud?.panel_cluster);
  const there = $derived(store.services.find((service) => service.same_cluster === false)?.cluster);
  const hereName = $derived(here ? t("cluster.name", { name: here }) : t("faq.panelCluster"));
  const thereName = $derived(there ? t("cluster.name", { name: there }) : t("faq.otherCluster"));

  const docs = "https://docs.discloud.com/platform-features";
  const dashboard = "https://discloud.com/dashboard";
  const machines = "https://login.tailscale.com/admin/machines";

  // Closing a long answer above can carry the one just opened out of view
  function reveal(event: Event) {
    const question = event.currentTarget as HTMLDetailsElement;
    const box = question.parentElement!;
    if (question.open) box.scrollTop -= Math.max(0, box.getBoundingClientRect().top + 8 - question.getBoundingClientRect().top);
  }
</script>

<!-- The words between ** are the ones to look for on screen -->
{#snippet rich(text: string)}
  {#each text.split("**") as part, index}{#if index % 2}<b>{part}</b>{:else}{part}{/if}{/each}
{/snippet}

{#snippet link(href: string, text: string)}
  <a {href} target="_blank" rel="noopener noreferrer">{text}<Icon name="ext" size={14} /></a>
{/snippet}

{#snippet question(index: number, title: string, answer: Snippet)}
  <details class="faq" name="faq" open={index === first} ontoggle={reveal}>
    <summary><span>{title}</span><Icon name="down" /></summary>
    <div class="ans">{@render answer()}</div>
  </details>
{/snippet}

{#snippet cluster()}
  <p>{t("faq.cluster.why")} {@render rich(here ? t("faq.cluster.needNamed", { name: here }) : t("faq.cluster.need"))}</p>
  <div class="dg">
    <figure class="bad" role="img" aria-label={t("faq.cluster.apartAlt")}>
      <figcaption><Icon name="alert" size={14} />{t("faq.cluster.apart")}</figcaption>
      <div>
        <div class="zone"><small>{hereName}</small><div class="nodo pa"><Icon name="box" size={14} />{t("path.panelShort")}</div></div>
        <div class="gap"><span><Icon name="x" size={12} /></span></div>
        <div class="zone"><small>{thereName}</small><div class="nodo"><Icon name="app" size={14} />App</div></div>
      </div>
    </figure>
    <figure class="good" role="img" aria-label={t("faq.cluster.togetherAlt")}>
      <figcaption><Icon name="check" size={14} />{t("faq.cluster.together")}</figcaption>
      <div class="zone">
        <small>{hereName}</small>
        <div class="nodo pa"><Icon name="box" size={14} />{t("path.panelShort")}</div>
        <div class="wire"></div>
        <div class="nodo"><Icon name="app" size={14} />App</div>
      </div>
    </figure>
  </div>
  <p>{t("faq.cluster.how")}</p>
  <ol>
    <li>{@render rich(t("faq.cluster.step.open"))}</li>
    <li>{t("faq.cluster.step.project")}</li>
    <li>{@render rich(t("faq.cluster.step.add"))}</li>
  </ol>
  <div class="note warn"><Icon name="alert" /><div class="g">{t("faq.cluster.dockerfile")}</div></div>
  <div class="x-links">
    {@render link(`${docs}/projects`, t("other.projects"))}
    {@render link(`${docs}/vlan`, t("other.vlan"))}
    {@render link(dashboard, t("discloud.open"))}
  </div>
{/snippet}

{#snippet name()}
  <div class="hop" role="img" aria-label={t("faq.name.alt")}>
    <div class="nodo pa"><Icon name="box" size={14} />{t("path.panelShort")}</div>
    <div class="lnk"><code>app-name</code><small>{t("template.onPort", { port: 3306 })}</small></div>
    <div class="nodo"><Icon name="db" size={14} />App</div>
  </div>
  <ol>
    <li>{@render rich(t("faq.name.step.open"))}</li>
    <li>{@render rich(t("faq.name.step.enable"))}</li>
    <li>{@render rich(t("faq.name.step.hostname"))}</li>
  </ol>
  <div class="note"><Icon name="info" /><div class="g">{t("faq.name.rebuild")}</div></div>
  <p class="muted">{t("faq.name.rule")}</p>
  <p>{@render rich(t("faq.name.database"))}</p>
  <div class="x-links">
    {@render link(`${docs}/vlan`, t("other.vlan"))}
    {@render link(dashboard, t("discloud.open"))}
  </div>
{/snippet}

{#snippet silent()}
  <p>{t("faq.silent.check")}</p>
  <ul>
    <li>{t("faq.silent.running")}</li>
    <li>{t("faq.silent.cluster")}</li>
    <li>{@render rich(t("faq.silent.vlan"))}</li>
    <li>{@render rich(t("faq.silent.name"))}</li>
    <li>{t("faq.silent.port")}</li>
  </ul>
  <div class="x-links">{@render link(`${docs}/vlan`, t("other.vlan"))}</div>
{/snippet}

{#snippet login()}
  <p>{t("faq.login.address")}</p>
  <p>{@render rich(t("faq.login.where"))}</p>
  <p class="muted">{t("faq.login.redis")}</p>
  <div class="x-links">
    {@render link(`${docs}/databases`, t("faq.login.docs"))}
    {@render link(`${dashboard}/databases`, t("discloud.open"))}
  </div>
{/snippet}

{#snippet expiry()}
  <p>{t("faq.expiry.why")}</p>
  <p>{t("faq.expiry.prevent")}</p>
  <ol>
    <li>{@render rich(t("faq.expiry.step.open"))}</li>
    <li>{@render rich(t("faq.expiry.step.disable"))}</li>
  </ol>
  <div class="note"><Icon name="info" /><div class="g">{@render rich(t("faq.expiry.expired"))}</div></div>
  <div class="x-links">
    {@render link("https://tailscale.com/kb/1028/key-expiry", t("faq.expiry.docs"))}
    {@render link(machines, t("action.openConsole"))}
  </div>
{/snippet}

<Modal title={t("faq.title")} onclose={() => ui.closeHelp()}>
  {@render question(0, t("faq.cluster.title"), cluster)}
  {@render question(1, t("faq.name.title"), name)}
  {@render question(2, t("faq.silent.title"), silent)}
  {@render question(3, t("faq.login.title"), login)}
  {@render question(4, t("faq.expiry.title"), expiry)}
</Modal>
