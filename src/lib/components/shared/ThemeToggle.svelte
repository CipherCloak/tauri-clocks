<script lang="ts">
  /// Header-bar button that switches between the light and dark themes.
  /// The PNG icon is used as a CSS mask so it renders in the current
  /// foreground color and stays visible in both themes.
  import { theme } from "../../stores/theme.svelte";
  import iconUrl from "../../../assets/dark-light.png";
</script>

<button
  class="theme-toggle"
  aria-label="Toggle color theme"
  title="Switch to {theme.current === 'dark' ? 'light' : 'dark'} theme"
  onclick={() => theme.toggle()}
>
  <span class="icon" style:--icon="url({iconUrl})"></span>
</button>

<style>
  .theme-toggle {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border: none;
    border-radius: 50%;
    background: var(--button-bg);
    color: var(--fg-color);
    cursor: pointer;
    transition: background 120ms ease;
  }

  .theme-toggle:hover {
    background: var(--button-hover-bg);
  }

  /* Paint the icon with the current foreground color via masking. */
  .icon {
    display: block;
    width: 16px;
    height: 16px;
    background-color: currentColor;
    -webkit-mask: var(--icon) center / contain no-repeat;
    mask: var(--icon) center / contain no-repeat;
  }
</style>
