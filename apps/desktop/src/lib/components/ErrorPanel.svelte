<script lang="ts">
  import { scanStore } from '../stores/scanStore'

  async function copyReport() {
    const report = $scanStore.errors
      .map((error) => `${error.kind}\t${error.path}\t${error.message}`)
      .join('\n')
    await navigator.clipboard.writeText(report)
  }
</script>

<section class="panel error-panel">
  <h3>Errors</h3>
  <p>{$scanStore.errors.length} skipped paths</p>
  {#if $scanStore.status === 'completedWithErrors'}
    <p class="notice">The scan completed with skipped paths. Some areas may require elevated permissions or platform-specific disk access.</p>
  {/if}
  {#if $scanStore.lastFailure}
    <p class="error-text">{$scanStore.lastFailure}</p>
  {/if}
  {#if $scanStore.errors.length > 0}
    <button type="button" class="secondary table-action" on:click={copyReport}>Copy report</button>
    <ul>
      {#each $scanStore.errors as error}
        <li>
          <strong>{error.kind}</strong>
          <span>{error.path}</span>
          <p>{error.message}</p>
        </li>
      {/each}
    </ul>
  {:else}
    <p>No recoverable scan errors so far.</p>
  {/if}
</section>
