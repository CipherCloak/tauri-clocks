<script lang="ts">
  /// GNOME-style linked view switcher (segmented buttons).
  interface Tab {
    id: string;
    label: string;
  }

  interface Props {
    tabs: readonly Tab[];
    /** Id of the currently active tab. */
    active: string;
    /** Callback fired when the user selects a tab. */
    onselect: (id: string) => void;
  }

  let { tabs, active, onselect }: Props = $props();
</script>

<div class="tab-bar" role="tablist">
  {#each tabs as tab (tab.id)}
    <button
      role="tab"
      class="tab"
      class:active={tab.id === active}
      aria-selected={tab.id === active}
      onclick={() => onselect(tab.id)}
    >
      {tab.label}
    </button>
  {/each}
</div>

<style>
  .tab-bar {
    display: flex;
    background: var(--tab-bg);
    border-radius: 8px;
    padding: 3px;
    gap: 3px;
  }

  .tab {
    border: none;
    background: transparent;
    color: var(--fg-color);
    font: inherit;
    font-size: 0.85rem;
    font-weight: 600;
    padding: 5px 16px;
    border-radius: 6px;
    cursor: pointer;
    transition: background 120ms ease;
  }

  .tab:hover {
    background: var(--tab-hover-bg);
  }

  .tab.active {
    background: var(--tab-active-bg);
    box-shadow: 0 1px 2px rgb(0 0 0 / 12%);
  }
</style>
