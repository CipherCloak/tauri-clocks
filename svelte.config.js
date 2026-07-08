import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

/// Svelte 5 compiler configuration.
/// `vitePreprocess` enables `<script lang="ts">` blocks in components.
export default {
  preprocess: vitePreprocess(),
};
