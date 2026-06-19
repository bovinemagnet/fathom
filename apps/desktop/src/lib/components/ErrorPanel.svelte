<script lang="ts">
  import { scanStore } from '../stores/scanStore'
</script>

<section class="panel error-panel">
  <h3>Errors</h3>
  <p>{$scanStore.errors.length} skipped paths</p>
  {#if $scanStore.errors.length > 0}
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
