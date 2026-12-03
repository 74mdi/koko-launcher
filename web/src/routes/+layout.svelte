<script>
  import { base } from '$app/paths';
  import '$lib/tokens.css';
  import '$lib/site.css';
  let { children } = $props();
</script>

<header>
  <a class="brand" href="{base}/">koko</a>
  <nav>
    <a href="{base}/download">download</a>
    <a href="{base}/docs">docs</a>
    <a href="https://github.com/74mdi/koko-launcher">source</a>
  </nav>
</header>
<main>{@render children()}</main>
<footer>
  Koko Launcher by <a href="https://7amdi.is-a.dev">7amdi</a>, inspired by
  <a href="https://prismlauncher.org">Prism Launcher</a>. MIT license. Not affiliated with Mojang or Microsoft.
</footer>
