# Interactive demo

A static GitHub Pages build of the real admin panel, running against
sample data simulated entirely in the browser. Visitors can click
through every tab, search the sample inbox, connect and disconnect
Gmail on an account card, add a Today account with any login code,
log an expired account back in, refresh, back up and restore, read
the request log, switch model, theme and language, and run the docs
examples. State lives in memory and resets on reload.

There is no backend behind the demo, no api key, no session, and no
real account. Every address uses `example.com`. The backup file the
demo downloads is a sample envelope in the real format shape, marked
`"demo": true`, and only the demo can restore it.

## How it works

`demo/build-demo.mjs` assembles the site from the panel assets in
`assets/web`, unchanged except for relative asset paths and two extra
tags. `demo/demo.js` replaces `window.fetch` for the panel API paths
and answers with the same JSON shapes as the Rust server, with small
delays so loading states behave like the real thing. The Rust server
never serves these files, so the real panel cannot change behaviour
because of the demo.

Build it locally:

```bash
node demo/build-demo.mjs demo-dist
```

Then serve `demo-dist` with any static file server.

## Publishing on GitHub Pages

`.github/workflows/pages.yml` builds the demo and deploys it with the
official Pages actions whenever the panel, the demo, or the OpenAPI
spec changes on `main`. It is separate from the release build
workflow and does not touch it.

One time setup in the repository settings:

1. Open the repository on GitHub, then **Settings**, then **Pages**.
2. Under **Build and deployment**, set **Source** to
   **GitHub Actions**.
3. Push to `main`, or run the **Deploy demo to GitHub Pages**
   workflow manually from the **Actions** tab.
4. The demo appears at
   `https://<owner>.github.io/TodayAI-Mail/` once the workflow
   finishes.

Nothing is published until the source is switched to GitHub Actions
in the settings, so merging this change alone does not put anything
online.

If `.github/workflows/pages.yml` is missing from the repository, add
it through the GitHub web editor with exactly this content. Some
automation tokens are not allowed to create workflow files, which is
why it may need this one manual step:

```yaml
name: Deploy demo to GitHub Pages

on:
  push:
    branches: [main]
    paths:
      - "assets/web/**"
      - "demo/**"
      - "openapi.yaml"
      - ".github/workflows/pages.yml"
  workflow_dispatch:

permissions:
  contents: read
  pages: write
  id-token: write

concurrency:
  group: pages
  cancel-in-progress: true

jobs:
  deploy:
    runs-on: ubuntu-latest
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 20
      - name: Assemble the demo site from the panel assets
        run: node demo/build-demo.mjs demo-dist
      - uses: actions/configure-pages@v5
      - uses: actions/upload-pages-artifact@v3
        with:
          path: demo-dist
      - id: deployment
        uses: actions/deploy-pages@v4
```
