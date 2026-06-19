<script lang="ts">
  import { settingsStore } from '../stores/settingsStore'
  import { scanStore } from '../stores/scanStore'

  let rootPath = ''

  async function start() {
    if (!rootPath.trim()) return
    const settings = $settingsStore
    await scanStore.startScan({
      root_path: rootPath,
      follow_symlinks: settings.followSymlinks,
      include_hidden: settings.includeHidden,
      stay_on_same_filesystem: false,
      calculate_physical_size: false,
    })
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
    <button type="button" on:click={start}>Choose folder</button>
  </div>

  <div class="placeholder-grid">
    <div class="placeholder-card">
      <h3>Recent scans</h3>
      <p>Recent scan history is coming soon.</p>
    </div>
    <div class="placeholder-card">
      <h3>Volumes</h3>
      <p>Drive shortcuts and richer volume metadata are placeholders in this first pass.</p>
    </div>
  </div>
</section>
