<script>
  import { base } from '$app/paths';
</script>

<h1>A small, fast Minecraft launcher.</h1>
<p>
  Koko Launcher keeps your instances, mods, Java versions and worlds in one compact window. It is written in Rust,
  runs on Linux, Windows and macOS, and has a CLI that does everything the window does.
</p>
<a class="btn" href="{base}/download">download</a>
<a class="btn quiet" href="{base}/docs">read the docs</a>

<h2>what it does</h2>
<ul>
  <li>Instances for vanilla, Fabric, Quilt, Forge and NeoForge.</li>
  <li>Mods, modpacks and shaders from Modrinth with icons and readme pages, and from CurseForge with your own API key.</li>
  <li>One-click modpack installs: a Modrinth pack becomes a new instance.</li>
  <li>Bedrock Edition on Linux out of the box: the official mcpelauncher build ships inside Koko (separate GPLv3 component), no flatpak or install steps. Needs the game bought on Google Play.</li>
  <li>Per-instance icons on the instance cards.</li>
  <li>Import Prism and MultiMC instances, Modrinth packs and CurseForge pack zips.</li>
  <li>Java runtimes found or downloaded per Minecraft version.</li>
  <li>World backups, screenshots list, server status.</li>
  <li>Microsoft sign-in with a device code. No offline accounts.</li>
</ul>

<h2>honest status</h2>
<p class="tag">v0.1.0 is an early release.</p>
<p>
  Instance creation, installs, mod search and launching are tested against the live services. Microsoft sign-in and
  CurseForge need a client ID and an API key that the project owner has not added yet, so those two paths are built
  but not tested against the real services. Builds are not code-signed. The full list is in
  <a href="https://github.com/74mdi/koko-launcher/blob/main/PROGRESS.md">PROGRESS.md</a>.
</p>
