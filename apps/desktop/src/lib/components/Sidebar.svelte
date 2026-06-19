<script lang="ts">
  import { scanStore } from '../stores/scanStore'
</script>

<aside class="sidebar">
  <div>
    <p class="eyebrow">Explore</p>
    <h1>Fathom</h1>
    <p class="tagline">Fathom your storage.</p>
  </div>

  <nav>
    <button type="button" class="nav-item active">Home</button>
    <button type="button" class="nav-item" disabled>Volumes</button>
    <button type="button" class="nav-item" disabled>Recent scans</button>
  </nav>

  <section class="volumes">
    <h2>Locations</h2>
    {#if $scanStore.volumes.length > 0}
      <ul>
        {#each $scanStore.volumes as volume}
          <li>{volume.name} · {volume.path}</li>
        {/each}
      </ul>
    {:else}
      <p>Volume list placeholder.</p>
    {/if}
  </section>
</aside>
