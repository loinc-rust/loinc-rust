import { ALL_PATHS, sitemap } from '#lib/sitemap.js';

export const prerender = true;

export const GET = () => sitemap(ALL_PATHS);
