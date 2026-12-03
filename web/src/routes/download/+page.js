import { API, shape } from '$lib/releases.js';

export const prerender = true;

// Build-time snapshot so the page works before any script runs.
// The browser asks GitHub again on load, so a new release shows up without a rebuild.
export async function load({ fetch }) {
  try {
    const r = await fetch(API, { headers: { accept: 'application/vnd.github+json' } });
    if (!r.ok) return { release: null };
    return { release: shape(await r.json()) };
  } catch {
    return { release: null };
  }
}
