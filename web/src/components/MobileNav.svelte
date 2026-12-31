<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { ui } from "../lib/ui.svelte";
  import Icon from "./Icon.svelte";
</script>

<nav class="bar" aria-label={t("nav.main")}>
  <a href="#/" aria-current={ui.route === "tunnels" ? "page" : undefined}><Icon name="list" size={22} />{t("nav.tunnels")}</a>
  <a href="#/report" aria-current={ui.route === "report" ? "page" : undefined}><Icon name="bug" size={22} />{t("nav.report")}</a>
  <a href="#/settings" aria-current={ui.route === "settings" ? "page" : undefined}><Icon name="gear" size={22} />{t("nav.settings")}</a>
</nav>
