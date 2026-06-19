<script lang="ts">
  import { settingsStore } from '../stores/settingsStore'
  import { scanStore } from '../stores/scanStore'
  import { uiStore } from '../stores/uiStore'

  async function scanVolume(path: string) {
    const settings = $settingsStore
    uiStore.showMain()
    await scanStore.startScan({
      root_path: path,
      follow_symlinks: settings.followSymlinks,
      include_hidden: settings.includeHidden,
      stay_on_same_filesystem: settings.stayOnSameFilesystem,
      calculate_physical_size: settings.calculatePhysicalSize,
    })
  }
</script>

<aside class="sidebar">
  <div>
    <p class="eyebrow">Explore</p>
    <h1>Fathom</h1>
    <p class="tagline">Fathom your storage.</p>
  </div>

  <nav>
    <button
      type="button"
      class="nav-item"
      class:active={$uiStore.panel === 'main'}
      on:click={() => uiStore.showMain()}>Home</button
    >
    <button type="button" class="nav-item" disabled>Recent scans</button>
    <button
      type="button"
      class="nav-item"
      class:active={$uiStore.panel === 'settings'}
      on:click={() => uiStore.showSettings()}>Settings</button
    >
  </nav>

  <section class="volumes">
    <h2>Locations</h2>
    {#if $scanStore.volumes.length > 0}
      <ul class="volume-list">
        {#each $scanStore.volumes as volume}
          <li>
            <button type="button" class="volume-button" on:click={() => scanVolume(volume.path)}>
              <span>{volume.name}</span>
              <small>{volume.path}</small>
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p>Volume list placeholder.</p>
    {/if}
  </section>
</aside>
