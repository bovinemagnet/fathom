<script lang="ts">
  import { getSunburstPlaceholder } from './layout'
  import { renderSunburstPlaceholder } from './render'

  const placeholder = renderSunburstPlaceholder(getSunburstPlaceholder())
</script>

<div class="placeholder-view">
  <h3>Sunburst</h3>
  <p>{placeholder}</p>
</div>
