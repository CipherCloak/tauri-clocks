/// Application entry point: mounts the root Svelte 5 component.
import { mount } from "svelte";
import App from "./App.svelte";
import { theme } from "./lib/stores/theme.svelte";
import "./styles/app.css";

// Apply the persisted (or OS-preferred) theme before first paint.
theme.init();

const app = mount(App, {
  target: document.getElementById("app")!,
});

export default app;
