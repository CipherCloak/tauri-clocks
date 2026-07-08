<script lang="ts">
  /// GNOME-style pill button. Variants follow Adwaita naming:
  /// - "suggested":  blue, the primary action (Start / Resume)
  /// - "destructive": red, actions that discard state (Stop / Reset)
  /// - "neutral":    gray, secondary actions (Pause / Lap)
  import type { Snippet } from "svelte";

  interface Props {
    variant?: "suggested" | "destructive" | "neutral";
    disabled?: boolean;
    onclick: () => void;
    children: Snippet;
  }

  let { variant = "neutral", disabled = false, onclick, children }: Props = $props();
</script>

<button class="control {variant}" {disabled} {onclick}>
  {@render children()}
</button>

<style>
  .control {
    border: none;
    font: inherit;
    font-size: 1rem;
    font-weight: 700;
    padding: 12px 32px;
    min-width: 120px;
    border-radius: 999px;
    cursor: pointer;
    transition:
      background 120ms ease,
      opacity 120ms ease;
  }

  .control:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .neutral {
    background: var(--button-bg);
    color: var(--fg-color);
  }
  .neutral:hover:not(:disabled) {
    background: var(--button-hover-bg);
  }

  .suggested {
    background: var(--accent-color);
    color: #ffffff;
  }
  .suggested:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .destructive {
    background: var(--destructive-color);
    color: #ffffff;
  }
  .destructive:hover:not(:disabled) {
    background: var(--destructive-hover);
  }
</style>
