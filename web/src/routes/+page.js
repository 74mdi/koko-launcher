import { API, shape } from '$lib/releases.js';

export const prerender = true;

export async function load({ fetch }) {
  try {
    const r = await fetch(API, { headers: { accept: 'application/vnd.github+json' } });
    return { release: r.ok ? shape(await r.json()) : null };
  } catch {
    return { release: null };
  }
}
