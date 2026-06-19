<script lang="ts">
  import { viewStore, type ViewMode } from '../stores/viewStore'

  const views: ViewMode[] = ['treemap', 'sunburst', 'list']
</script>

<div class="view-switcher">
  {#each views as view}
    <button
      type="button"
      class:selected={$viewStore.selectedView === view}
      on:click={() => viewStore.setSelectedView(view)}
    >
      {view}
    </button>
  {/each}
</div>
