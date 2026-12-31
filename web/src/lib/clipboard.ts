import { t } from "./i18n.svelte";
import { ui } from "./ui.svelte";

// navigator.clipboard only exists on HTTPS or localhost, and the panel is served over plain HTTP
function copyWithSelection(text: string): boolean {
  const area = document.createElement("textarea");
  area.value = text;
  // Fixed and read-only, so phones neither scroll to it nor open the keyboard
  area.readOnly = true;
  Object.assign(area.style, { position: "fixed", top: "0", left: "0", opacity: "0" });
  const focused = document.activeElement;
  // Outside an open dialog everything is inert, and a popover closes when focus leaves it
  const host = focused?.closest(".pop, dialog") ?? document.querySelector("dialog[open]") ?? document.body;
  host.append(area);
  area.focus({ preventScroll: true });
  area.select();
  const copied = document.execCommand("copy");
  area.remove();
  if (focused instanceof HTMLElement) focused.focus({ preventScroll: true });
  return copied;
}

export async function copy(text: string, done = t("toast.copied")): Promise<boolean> {
  let copied: boolean;
  if (navigator.clipboard) {
    copied = await navigator.clipboard.writeText(text).then(
      () => true,
      () => copyWithSelection(text),
    );
  } else {
    copied = copyWithSelection(text);
  }
  ui.toast(copied ? done : t("toast.copyFail"), copied ? "success" : "error");
  return copied;
}
