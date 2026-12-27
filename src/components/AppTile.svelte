<script lang="ts">
  import { appInitial, tileGradient } from '../lib/catalog';

  let { id, name, size = 'md' }: { id: string; name: string; size?: 'xs' | 'sm' | 'md' | 'lg' } = $props();
</script>

<div
  class="tile {size === 'md' ? '' : size}"
  style={`background:${tileGradient(id)}`}
  aria-hidden="true"
  title="Плитка-инициал (не логотип приложения)"
>
  {appInitial(name)}
</div>
