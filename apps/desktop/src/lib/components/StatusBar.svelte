<script lang="ts">
  import { scanStore } from '../stores/scanStore'
  import { formatBytes } from '../formatBytes'
</script>

<footer class="status-bar panel">
  {#if $scanStore.progress}
    <span>Status: {$scanStore.status}</span>
    <span>{$scanStore.progress.files_scanned.toLocaleString()} files</span>
    <span>{$scanStore.progress.directories_scanned.toLocaleString()} folders</span>
    <span>{formatBytes($scanStore.progress.apparent_bytes)}</span>
    <span>{$scanStore.progress.errors} errors</span>
    {#if $scanStore.progress.current_path}
      <span class="truncate">{$scanStore.progress.current_path}</span>
    {/if}
  {:else}
    <span>Status: waiting to scan</span>
  {/if}
</footer>
