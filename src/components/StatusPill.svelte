<script lang="ts">
  import { VERIFICATION_LABELS, VERIFICATION_SHORT, VERIFICATION_TONE } from '../lib/catalog';

  let { status, short = false, dot = true }: { status: string; short?: boolean; dot?: boolean } = $props();

  const label = $derived(
    short ? (VERIFICATION_SHORT[status] ?? status) : (VERIFICATION_LABELS[status] ?? status),
  );
  const tone = $derived(VERIFICATION_TONE[status] ?? 'gray');
</script>

<span class="pill {tone}" title={VERIFICATION_LABELS[status] ?? status}>
  {#if dot}<span class="dot"></span>{/if}{label}
</span>
