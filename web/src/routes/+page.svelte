<script>
  import { base } from '$app/paths';
  import Download from '$lib/Download.svelte';
  let { data } = $props();
  const shots = [
    { src: 'mods.png', alt: 'Mods tab with a Modrinth search for shaders', cap: 'Mods and shaders from Modrinth, with icons' },
    { src: 'bedrock.png', alt: 'Bedrock Edition instance page', cap: 'Bedrock Edition through the headless client' },
    { src: 'settings.png', alt: 'Settings page with update and launch options', cap: 'Settings: launch behavior, updates, Discord' }
  ];
</script>

<section class="hero">
  <h1>A small, fast Minecraft launcher.</h1>
  <p>
    Instances, mods, Java versions and worlds in one compact window. Written in Rust for Linux, Windows and macOS,
    with a CLI that does everything the window does.
  </p>
  <Download initial={data.release} compact />
  <p class="links"><a href="{base}/download">all downloads</a> · <a href="{base}/docs">docs</a> · <a href="https://github.com/74mdi/koko-launcher">source</a></p>
</section>

<figure class="shot main">
  <img src="{base}/shots/{shots[0].src}" alt={shots[0].alt} width="1100" height="720" />
  <figcaption>{shots[0].cap}</figcaption>
</figure>

<div class="pair">
  {#each shots.slice(1) as s}
    <figure class="shot">
      <img src="{base}/shots/{s.src}" alt={s.alt} width="1100" height="720" loading="lazy" />
      <figcaption>{s.cap}</figcaption>
    </figure>
  {/each}
</div>
<p class="dim">Screenshots are the real window, captured from the current build.</p>

<h2>what it does</h2>
<ul class="feat">
  <li><b>Instances</b>Vanilla, Fabric, Quilt, Forge and NeoForge, each with its own icon.</li>
  <li><b>Mods</b>Modrinth search with icons and readmes, one-click modpacks. CurseForge with your own API key.</li>
  <li><b>Bedrock</b>Runs the official headless mcpelauncher client, no Qt window. You import your own APK once.</li>
  <li><b>Import</b>Prism and MultiMC instances, Modrinth packs and CurseForge zips.</li>
  <li><b>Java</b>Runtimes found or downloaded per Minecraft version.</li>
  <li><b>Worlds</b>Backups, screenshots, server status, playtime per instance.</li>
  <li><b>Updates</b>Checksum-verified self-update with rollback. Off with one toggle.</li>
  <li><b>Sign-in</b>Offline profiles work with no account and no network. Microsoft sign-in (device code) is optional, for online-mode servers and Realms.</li>
</ul>

<h2>honest status</h2>
<p>
  Early releases. Instance creation, installs, mod search and launching are tested against live services. Microsoft
  sign-in and CurseForge need a client ID and an API key the project owner has not added yet, so those paths are built
  but not tested against the real services. Bedrock gameplay is untested with a real game. Builds are not code-signed.
  The full list is in <a href="https://github.com/74mdi/koko-launcher/blob/main/PROGRESS.md">PROGRESS.md</a>.
</p>
