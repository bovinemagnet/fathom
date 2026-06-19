<script lang="ts">
  import { settingsStore } from '../stores/settingsStore'
  import { uiStore } from '../stores/uiStore'

  function onTheme(event: Event) {
    settingsStore.updateSetting('theme', (event.currentTarget as HTMLSelectElement).value as any)
  }

  function onDefaultView(event: Event) {
    settingsStore.updateSetting('defaultView', (event.currentTarget as HTMLSelectElement).value as any)
  }

  function onToggle(
    key:
      | 'followSymlinks'
      | 'includeHidden'
      | 'stayOnSameFilesystem'
      | 'calculatePhysicalSize'
      | 'reducedMotion',
    event: Event,
  ) {
    settingsStore.updateSetting(key, (event.currentTarget as HTMLInputElement).checked)
  }
</script>

<section class="panel settings-panel">
  <header class="settings-header">
    <div>
      <p class="eyebrow">Preferences</p>
      <h2>Settings</h2>
      <p>Changes are saved locally and apply to your next scan.</p>
    </div>
    <button type="button" class="secondary" on:click={() => uiStore.showMain()}>Done</button>
  </header>

  <div class="settings-group">
    <h3>Appearance</h3>
    <label class="field">
      <span>Theme</span>
      <select value={$settingsStore.theme} on:change={onTheme}>
        <option value="system">System</option>
        <option value="dark">Dark</option>
        <option value="light">Light</option>
      </select>
    </label>
    <label class="field">
      <span>Default view</span>
      <select value={$settingsStore.defaultView} on:change={onDefaultView}>
        <option value="list">List</option>
        <option value="treemap">Treemap</option>
        <option value="sunburst">Sunburst</option>
      </select>
    </label>
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.reducedMotion}
        on:change={(event) => onToggle('reducedMotion', event)}
      />
      Reduce motion
    </label>
  </div>

  <div class="settings-group">
    <h3>Scanning</h3>
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.includeHidden}
        on:change={(event) => onToggle('includeHidden', event)}
      />
      Include hidden files
    </label>
    <p class="hint">Hidden files are counted by default so totals match your disk.</p>
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.followSymlinks}
        on:change={(event) => onToggle('followSymlinks', event)}
      />
      Follow symlinks
    </label>
    <p class="hint">Off by default to avoid loops and double-counting.</p>
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.stayOnSameFilesystem}
        on:change={(event) => onToggle('stayOnSameFilesystem', event)}
      />
      Stay on the same filesystem
    </label>
    <p class="hint">Skips mounted volumes so a scan stays within one disk.</p>
    <label class="setting-row">
      <input
        type="checkbox"
        checked={$settingsStore.calculatePhysicalSize}
        on:change={(event) => onToggle('calculatePhysicalSize', event)}
      />
      Calculate disk usage (physical size)
    </label>
    <p class="hint">
      Records allocated-on-disk size so the toolbar can switch to disk usage. Apparent size may
      differ because of compression, sparse files, hard links, clones, or snapshots.
    </p>
  </div>

  <div class="settings-group">
    <h3>Privacy</h3>
    <p class="hint">
      Fathom is local-first. Scans never leave your machine and no account or telemetry is used.
    </p>
  </div>
</section>
