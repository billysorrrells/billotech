# BSE Distribution — Billo OS wiring

- Tables (schema `music`): `dco_requirements` (phases 0–3), `dco_dsps`, `dco_documents`, `dco_library`, `dco_learnings`, `dco_runs`, `dco_releases`; per-song paperwork stays in `mutants.song_paperwork`.
- Read RPC: `public.distribution_company()` (anon-callable, read-only).
- Automation: `music.dco_daily()` on pg_cron job `distribution-company-daily` (`23 11 * * *` UTC = 5:23 am Houston). Checks every issuer link, pulls new Internet Archive titles, logs to `dco_runs`.
- Page: https://billysorrells.com/billotech/apps/record-tracker/distribution/company/
- Library: `src/library/ia_library.json` (324 IA hits), public-domain texts read in full: CRS LSB10181, House hearing CHRG-109hhrg99724.
