<script lang="ts">
  import { chooseFolder } from '../api/tauri'
  import { settingsStore } from '../stores/settingsStore'
  import { scanStore } from '../stores/scanStore'

  let rootPath = ''
  let pickerError: string | null = null

  async function startPath(path = rootPath) {
    const trimmed = path.trim()
    if (!trimmed) return
    const settings = $settingsStore
    await scanStore.startScan({
      root_path: trimmed,
      follow_symlinks: settings.followSymlinks,
      include_hidden: settings.includeHidden,
      stay_on_same_filesystem: settings.stayOnSameFilesystem,
      calculate_physical_size: settings.calculatePhysicalSize,
    })
  }

  async function pickFolder() {
    pickerError = null
    try {
      const selected = await chooseFolder()
      if (!selected) return
      rootPath = selected
      await startPath(selected)
    } catch (error) {
      pickerError = error instanceof Error ? error.message : String(error)
    }
  }
</script>

<section class="panel home-screen">
  <div>
    <p class="eyebrow">Understand your disk at a glance</p>
    <h2>Fathom your storage.</h2>
    <p>
      Start with a folder path to scan locally. The prototype progressively streams sizes,
      counts, and recoverable errors from the Rust scanner.
    </p>
  </div>

  <div class="path-picker">
    <label for="root-path">Folder path</label>
    <input id="root-path" bind:value={rootPath} placeholder="/Users/example" />
    <div class="actions inline-actions">
      <button type="button" on:click={pickFolder}>Choose folder</button>
      <button type="button" class="secondary" on:click={() => startPath()} disabled={!rootPath.trim()}>Scan path</button>
    </div>
    {#if pickerError}
      <p class="error-text">{pickerError}</p>
    {/if}
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.includeHidden}
        on:change={(event) =>
          settingsStore.updateSetting('includeHidden', (event.currentTarget as HTMLInputElement).checked)}
      />
      Include hidden files
    </label>
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.followSymlinks}
        on:change={(event) =>
          settingsStore.updateSetting('followSymlinks', (event.currentTarget as HTMLInputElement).checked)}
      />
      Follow symlinks
    </label>
  </div>

  <div class="placeholder-grid">
    <div class="placeholder-card">
      <h3>Recent scans</h3>
      <p>Recent scan history is coming soon.</p>
    </div>
    <div class="placeholder-card">
      <h3>Volumes</h3>
      <p>Drive shortcuts are listed in the sidebar and can be scanned directly.</p>
    </div>
  </div>
</section>
