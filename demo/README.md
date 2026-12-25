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
