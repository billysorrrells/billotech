# Oz — BilloTech

Live page: https://billysorrells.com/billotech/oz/

- `source/` — the full Oz package (Rust workspace in `source/app`, installer, engine lock). Zip this folder as `Oz/` to make the download.
- `site/` — the product page and its images, as deployed under `/billotech/oz/`.
- `deploy/payload.json` — the exact files sent to the add-only `netlify-deploy` function for the launch (includes the patched `/billotech/index.html` with the Oz card between the `billo:oz-card` markers).
