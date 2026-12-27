<script lang="ts">
  import { ICONS, type IconName } from '../lib/icons';

  let { name, class: className = '' }: { name: IconName; class?: string } = $props();
</script>

<svg class="ic {className}" viewBox="0 0 24 24" aria-hidden="true" focusable="false">{@html ICONS[name]}</svg>
