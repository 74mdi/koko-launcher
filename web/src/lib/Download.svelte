<script>
  import { onMount } from 'svelte';
  import { base } from '$app/paths';
  import Icon from '$lib/Icon.svelte';
  import { API, shape, recommend, linuxAlternatives, detectDistro, formatSize, OS_LABEL, DISTRO_LABEL, DISTRO_CHOICES, SHORT, installPlan } from '$lib/releases.js';

  let { initial = null, compact = false } = $props();
  let release = $state(initial);
  let failed = $state(false);
  let pick = $state(null);
  let alts = $state([]);
  let distro = $state(null);
  let chosen = $state(null);
  let cmdOs = $state(null);
  let arm = $state(false);
  let copiedCmd = $state(false);
  const KEY = 'koko-distro';
  let copied = $state('');

  const groups = $derived(
    release
      ? ['windows', 'macos', 'linux', 'other']
          .map((os) => ({ os, items: release.assets.filter((a) => a.os === os).sort(rank) }))
          .filter((g) => g.items.length)
      : []
  );

  const rank = (a, b) =>
    Number(!!b.main) - Number(!!a.main) ||
    (a.arch === 'arm64') - (b.arch === 'arm64') ||
    a.name.localeCompare(b.name);

  function choose() {
    if (!release) return;
    const nav = navigator;
    const plat = nav.userAgentData?.platform || nav.platform || '';
    pick = recommend(release.assets, nav.userAgent, plat, chosen);
    alts = linuxAlternatives(release.assets, pick, nav.userAgent, plat);
    arm = /aarch64|arm64/i.test(nav.userAgent + ' ' + plat);
    distro = pick?.os === 'linux' ? (chosen && chosen !== 'other' ? chosen : chosen ? null : detectDistro(nav.userAgent)) : null;
  }

  function setDistro(d) {
    chosen = d;
    try { localStorage.setItem(KEY, d); } catch {}
    choose();
  }

  onMount(async () => {
    try { chosen = localStorage.getItem(KEY); } catch {}
    choose();
    try {
      const r = await fetch(API, { headers: { accept: 'application/vnd.github+json' } });
      if (!r.ok) throw new Error(String(r.status));
      release = shape(await r.json());
      choose();
      failed = false;
    } catch {
      // Keep whatever the build captured; say so when there is nothing at all.
      failed = !release;
    }
  });

  async function copy(a) {
    try {
      await navigator.clipboard.writeText(a.sha256);
      copied = a.file;
      setTimeout(() => (copied = ''), 1600);
    } catch {}
  }

  const osNow = $derived(cmdOs ?? pick?.os ?? 'linux');
  const plan = $derived(release ? installPlan(release.assets, osNow, osNow === 'linux' ? (chosen && chosen !== 'other' ? chosen : chosen ? null : distro) : null, arm) : null);
  async function copyCmd() {
    try { await navigator.clipboard.writeText(plan.cmd); copiedCmd = true; setTimeout(() => (copiedCmd = false), 1600); } catch {}
  }

  const when = (d) => new Date(d).toISOString().slice(0, 10);
</script>

{#if release}
  <div class="hero-dl">
    {#if pick}
      <!-- On the landing page (compact) the button only leads to the download page; the file is picked there. -->
      <a class="btn big" href={compact ? `${base}/download` : pick.url}>
        <Icon name="download" />
        <span>Download for {OS_LABEL[pick.os]}</span>
        <small>{release.tag}{compact ? '' : ' · ' + formatSize(pick.size)}</small>
      </a>
      {#if compact}
        <p class="dim">Opens the download page, where {pick.name} is suggested for you.</p>
      {:else}
        <p class="dim">{pick.name}. Other systems and formats are in the list below.</p>
      {/if}
      {#if pick.os === 'linux' && !compact}
        <p class="dim">
          {#if chosen}Showing the pick for your choice below.
          {:else if distro}Looks like {DISTRO_LABEL[distro]} (from your browser, which can be wrong).
          {:else}Your browser does not say which distro this is, so the AppImage is the pick; it runs on most.{/if}
          {#if alts.length}
            Also:
            {#each alts as a, i}<a href={a.url}>{SHORT[a.kind]}</a>{i < alts.length - 1 ? ', ' : ''}{/each}.
          {/if}
        </p>
        <p class="picker">
          <span class="dim">I use:</span>
          {#each DISTRO_CHOICES as [id, label]}
            <button class:on={(chosen ?? distro) === id} onclick={() => setDistro(id)}>{label}</button>
          {/each}
        </p>
        {#if alts.some((a) => a.kind === 'flatpak')}
          <p class="dim">Flatpak: <code>flatpak install --user ./{alts.find((a) => a.kind === 'flatpak').file}</code></p>
        {/if}
      {/if}
    {:else}
      <a class="btn big" href={release.url}><Icon name="github" /><span>Latest release {release.tag}</span></a>
    {/if}
  </div>
{:else if failed}
  <p class="warn">Could not reach GitHub just now. The release page always works:</p>
  <a class="btn" href="https://github.com/74mdi/koko-launcher/releases/latest">latest release on GitHub</a>
{:else}
  <p class="dim">Looking up the latest release...</p>
{/if}

{#if release && !compact && plan}
  <h2>install from the terminal</h2>
  <p class="picker">
    <span class="dim">System:</span>
    {#each [['windows', 'Windows'], ['macos', 'macOS'], ['linux', 'Linux']] as [id, label]}
      <button class:on={osNow === id} onclick={() => (cmdOs = id)}>{label}</button>
    {/each}
  </p>
  {#if osNow === 'linux'}
    <p class="dim">
      Auto-detected distro: <strong>{(chosen && chosen !== 'other' ? DISTRO_LABEL[chosen] : chosen ? null : distro && DISTRO_LABEL[distro]) ?? 'not recognized'}</strong>.
      The script re-checks your real distro when it runs. If it does not recognize it, it installs the AppImage and adds Koko Launcher to your app launcher with its icon.
    </p>
  {/if}
  <div class="cmdwrap">
    <pre class="cmd">{plan.cmd}</pre>
    <button class="copytxt" class:done={copiedCmd} onclick={copyCmd} aria-label={copiedCmd ? 'Copied' : 'Copy command'}>
      <span class="t-copy" aria-hidden="true">copy</span><span class="t-done" aria-hidden="true">copied</span>
    </button>
    <span class="sr" role="status">{copiedCmd ? 'Copied' : ''}</span>
  </div>
  {#if plan.asset}
    <p class="dim">
      Will download <strong>{plan.asset.file}</strong> ({release.tag}, {formatSize(plan.asset.size)}), check its SHA-256 against
      the release, then {plan.how}.
    </p>
  {/if}
{/if}

{#if release && !compact}
  <p class="meta">
    <strong>{release.tag}</strong> · released {when(release.date)} ·
    <a href={release.url}>release notes</a>
    {#if release.sums}· <a href={release.sums}>SHA256SUMS</a>{/if}
  </p>

  {#each groups as g}
    <section>
      <h2>{OS_LABEL[g.os]}</h2>
      <ul class="files">
        {#each g.items as a}
          <li class:rec={pick && pick.file === a.file}>
            <span class="ico"><Icon name={a.icon} size={20} /></span>
            <a class="nm" href={a.url}>
              {a.name}
              {#if pick && pick.file === a.file}<em>recommended</em>{/if}
              <small>{a.file}</small>
            </a>
            <span class="sz">{formatSize(a.size)}</span>
            {#if a.sha256}
              <button class="sum" title="copy the full SHA-256: {a.sha256}" onclick={() => copy(a)}>
                {copied === a.file ? 'copied' : 'sha256 ' + a.sha256.slice(0, 10)}
              </button>
            {:else}
              <span class="sum none">no hash</span>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
{/if}
