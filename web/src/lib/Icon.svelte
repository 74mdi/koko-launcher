<script>
  let { name, size = 18 } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="square" aria-hidden="true">
  {#if name === 'windows'}
    <rect x="3" y="3" width="8" height="8" /><rect x="13" y="3" width="8" height="8" /><rect x="3" y="13" width="8" height="8" /><rect x="13" y="13" width="8" height="8" />
  {:else if name === 'apple'}
    <rect x="3" y="5" width="18" height="12" /><path d="M2 20h20" />
  {:else if name === 'linux'}
    <path d="M4 5h16v14H4z" /><path d="M8 10l3 2-3 2M13 15h4" />
  {:else if name === 'appimage'}
    <rect x="3" y="4" width="18" height="16" /><path d="M3 9h18M6 6.5h.01M9 6.5h.01" />
  {:else if name === 'package'}
    <path d="M12 3l8 4v10l-8 4-8-4V7z" /><path d="M4 7l8 4 8-4M12 11v10" />
  {:else if name === 'archive'}
    <rect x="3" y="4" width="18" height="5" /><path d="M5 9v11h14V9M10 13h4" />
  {:else if name === 'shield'}
    <path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z" /><path d="M8.5 12l2.5 2.5L16 9.5" />
  {:else if name === 'download'}
    <path d="M12 4v11M7 11l5 5 5-5M5 20h14" />
  {:else if name === 'github'}
    <path d="M9 19c-4 1.2-4-2-6-2.5M15 21v-3.2c0-1 .1-1.5-.5-2.2 2.700-.3 5.500-1.300 5.500-6a4.600 4.600 0 0 0-1.300-3.200 4.300 4.300 0 0 0-.1-3.200s-1-.3-3.400 1.300a11.700 11.700 0 0 0-6.200 0C6.600 2.900 5.600 3.200 5.600 3.200a4.300 4.300 0 0 0-.1 3.200A4.600 4.600 0 0 0 4.200 9.600c0 4.600 2.800 5.700 5.500 6-.6.600-.6 1.200-.5 2.200V21" />
  {:else}
    <path d="M6 3h8l4 4v14H6z" /><path d="M14 3v4h4" />
  {/if}
</svg>
