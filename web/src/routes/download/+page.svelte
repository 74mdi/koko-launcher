<script>
  import { base } from '$app/paths';
  import Download from '$lib/Download.svelte';
  let { data } = $props();
</script>

<h1>Download Koko Launcher</h1>
<p>The newest release, pulled straight from GitHub. Every file is listed with its size and SHA-256.</p>

<Download initial={data.release} />

<p>
  The installer scripts are plain text, read them first:
  <a href="https://github.com/74mdi/koko-launcher/blob/main/scripts/install.sh">install.sh</a> and
  <a href="https://github.com/74mdi/koko-launcher/blob/main/scripts/install.ps1">install.ps1</a>.
  Options: <code>--version X.Y.Z</code>, <code>--method deb|rpm|tarball|appimage|flatpak</code>, <code>--dry-run</code>.
</p>

<h2>verify</h2>
<pre>sha256sum -c SHA256SUMS --ignore-missing</pre>
<p>
  The Windows and macOS builds are not code-signed, so expect a SmartScreen or Gatekeeper warning. The packaging
  scripts that have not run on a real machine are listed in <a href="{base}/docs/packaging">packaging notes</a>.
  Bedrock Edition needs an x86_64 Linux machine for now; the ARM64 packages are built and checked in CI.
</p>
