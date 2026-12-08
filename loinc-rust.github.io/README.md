# loinc-rust.github.io

Source for the [loinc-rust](https://github.com/loinc-rust) GitHub Pages site,
a landing page for the [`loinc-rust`](https://crates.io/crates/loinc-rust)
crate.

> [!NOTE]
> The standalone `loinc-rust/loinc-rust.github.io` repo is a read-only
> export of this directory, made with `git subtree`. Make changes in
> [`loinc-rust/loinc-rust`](https://github.com/loinc-rust/loinc-rust)'s `loinc-rust.github.io/` and publish
> them from there with `make publish`.

Built with SvelteKit 3 + Svelte 5 (prerendered with
`@sveltejs/adapter-static`) and the
[Lily Design System](https://lilydesignsystem.github.io/); see
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

## Locales

The site is translated into English, 中文, हिन्दी, Cymraeg, and العربية, each at
`/<locale>/` (for example `/zh-cn/`). See [`locales/README.md`](locales/README.md).

## Develop

```sh
pnpm install
pnpm run dev
```

## Build

```sh
pnpm run build   # static output in build/
pnpm run preview
```

## Deploy

Pushing to `main` in the pages repo runs
[`.github/workflows/deploy.yml`](.github/workflows/deploy.yml), which builds
the site and publishes it via `actions/deploy-pages`. Set the repo's Pages
source to "GitHub Actions" in Settings → Pages.

## License

The site source is Apache-2.0 ([LICENSE](LICENSE)).

LOINC® is a registered United States trademark of Regenstrief Institute, Inc. This project is an independent work: it is not affiliated with, endorsed by, or certified by Regenstrief Institute, and it ships no LOINC content.
