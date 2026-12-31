<script lang="ts">
  import { api, errorText } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { store } from "../lib/store.svelte";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";

  let token = $state("");
  let failure = $state("");
  let busy = $state(false);

  async function connect(event: SubmitEvent) {
    event.preventDefault();
    busy = true;
    failure = "";
    try {
      await api("/discloud/token", "PUT", { token });
      token = "";
      await store.loadDiscloud();
    } catch (error) {
      failure = errorText(error);
    } finally {
      busy = false;
    }
  }
</script>

<form class="fields" onsubmit={connect}>
  <Field label={t("discloud.token")} help={t("discloud.tokenHelp")} type="password" required bind:value={token} />
  {#if failure}<div class="note err" role="alert"><Icon name="alert" /><div class="g">{failure}</div></div>{/if}
  <button type="submit" class="btn pri" disabled={busy}>{t("discloud.connect")}</button>
</form>
