import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { i18n } from "./lib/i18n.svelte";
import { prefs } from "./lib/prefs.svelte";

prefs.applyTheme();
await i18n.init();
mount(App, { target: document.getElementById("app")! });
