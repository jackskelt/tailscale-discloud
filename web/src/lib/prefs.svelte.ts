import { storage } from "./storage";
import type { Addresses } from "./types";

type Theme = "dark" | "light";

const ADDRESS_KINDS = [
  { key: "magicdns", label: "MagicDNS", field: "magicdns_hostname" },
  { key: "dnsname", label: "DNSName", field: "dns_name" },
  { key: "ipv4", label: "IPv4", field: "ipv4" },
  { key: "ipv6", label: "IPv6", field: "ipv6" },
] as const;

export type AddressKind = (typeof ADDRESS_KINDS)[number]["key"];

export interface Address {
  key: AddressKind;
  label: string;
  host: string;
}

/** The addresses the node has, with IPv6 bracketed so a port can follow. */
export function addressList(node: Addresses | null): Address[] {
  if (!node) return [];
  return ADDRESS_KINDS.map(({ key, label, field }) => ({
    key,
    label,
    host: key === "ipv6" && node[field] ? `[${node[field]}]` : node[field],
  })).filter((address) => address.host);
}

class Prefs {
  theme = $state<Theme>(
    (storage.get("theme") as Theme | null) ??
      (matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark"),
  );
  display = $state(storage.get("nodeDisplay") ?? "magicdns");

  applyTheme() {
    document.documentElement.dataset.theme = this.theme;
  }

  toggleTheme() {
    this.theme = this.theme === "dark" ? "light" : "dark";
    storage.set("theme", this.theme);
    this.applyTheme();
  }

  setDisplay(key: AddressKind) {
    this.display = key;
    storage.set("nodeDisplay", key);
  }

  preferred(node: Addresses | null): Address | undefined {
    const list = addressList(node);
    return list.find((address) => address.key === this.display) ?? list[0];
  }
}

export const prefs = new Prefs();
