<script>
  import { base } from '$app/paths';
</script>

<h1>Docs</h1>
<h2>command line</h2>
<pre>koko create demo --mc 1.21.4 --loader fabric
koko mods search sodium --mc 1.21.4 --loader fabric
koko mods add demo sodium
koko worlds demo
koko backup demo "My World"
koko launch demo</pre>
<p>Run <code>koko --help</code> for the full list.</p>

<h2>accounts</h2>
<p>
  Sign in with Microsoft using the device code flow. Microsoft sign-in is optional; offline profiles need no account, but online-mode servers and Realms do. You need your own Azure
  application client ID; see <a href="https://github.com/74mdi/koko-launcher/blob/main/docs/microsoft-login.md">microsoft-login.md</a>.
</p>

<h2>curseforge</h2>
<p>Set <code>KOKO_CURSEFORGE_KEY</code> or put the key in settings. Get a key from the CurseForge console.</p>

<h2>more</h2>
<ul>
  <li><a href="{base}/docs/packaging">packaging notes</a></li>
  <li><a href="https://github.com/74mdi/koko-launcher/blob/main/docs/migration-from-prism.md">moving from Prism</a></li>
  <li><a href="https://github.com/74mdi/koko-launcher/blob/main/docs/architecture.md">architecture</a></li>
  <li><a href="https://github.com/74mdi/koko-launcher/blob/main/docs/performance.md">performance budgets</a></li>
</ul>
