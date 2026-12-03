<script>
  import { base } from '$app/paths';
</script>

<h1>Download</h1>
<p>Every release is on GitHub with a <code>SHA256SUMS</code> file. Check it before you run anything.</p>
<a class="btn" href="https://github.com/74mdi/koko-launcher/releases/latest">latest release</a>

<h2>formats</h2>
<table>
  <thead><tr><th>system</th><th>files</th></tr></thead>
  <tbody>
    <tr><td>Linux</td><td>.deb, .rpm, AppImage, Flatpak manifest, PKGBUILD</td></tr>
    <tr><td>Windows</td><td>NSIS installer (.exe), portable .zip</td></tr>
    <tr><td>macOS</td><td>.dmg, .app</td></tr>
  </tbody>
</table>
<p>
  The Windows and macOS builds are not signed, so expect a SmartScreen or Gatekeeper warning. The packaging
  scripts that are not yet run on a real machine are listed in <a href="{base}/docs/packaging">packaging notes</a>.
</p>

<h2>verify</h2>
<pre>sha256sum -c SHA256SUMS --ignore-missing</pre>
