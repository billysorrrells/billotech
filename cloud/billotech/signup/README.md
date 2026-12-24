# BilloTech signup capture

Replaces the `mailto:` links, which captured nothing. Writes into
`billotech_signups` through the `billotech_signup` RPC.

## Install

Set `BTX_KEY` in `billo-signup.html` to the same publishable key the sibling
pages already use (see `cloud/billotech/pro/index.html`). Until you do, the
widget refuses to send and says so instead of failing silently.

That key is a **publishable** key and belongs in page source. The service key
must never appear here.

Then paste the file's contents into a page and drop in a mount point:

```html
<!-- general newsletter signup -->
<div class="btx-signup"></div>

<!-- signup tied to one product -->
<div class="btx-signup" data-slug="billo-clip"></div>
```

Multiple mount points on one page are fine. Each mounts once, even if the
snippet is included twice.

`data-slug` must name a **published** row in `billotech_products`. An unpublished
or unknown slug comes back as `unknown product` — so a product still in draft
cannot collect signups until it is published.

## The one trap

The endpoint answers **HTTP 200 even when it rejects the address.** A bad email
returns `200` with `{"ok": false, "error": "..."}`. Branch on the body's `ok`
field; `response.ok` alone will report failures as successes.

## What the server guarantees

- The address is lowercased and trimmed before storage.
- The same answer comes back whether or not an address was already on the list,
  so the list cannot be enumerated through this endpoint.
- Duplicates are dropped. This relies on the `NULLS NOT DISTINCT` unique index
  on `(email, slug)`: without it, a general signup with no slug inserts a fresh
  row on **every** submit. That bug was live and is fixed — don't recreate the
  index without `NULLS NOT DISTINCT`.

## Not handled here

There is **no rate limiting**. `billotech_signup` is callable by `anon`, so
anyone can submit unlimited distinct addresses. Dedupe caps what any single
address can do, but it does not stop bulk junk. If that becomes a problem, put
a check in front of the endpoint — this widget cannot solve it.

## Tests

```bash
node cloud/billotech/signup/test_signup_widget.js
```

13 checks in a real browser with `fetch` stubbed, so it needs no key and makes
no network calls. Covers the HTTP-200-rejection trap, the double-submit guard,
the unconfigured-key guard, and that the form actually hides after success
(it did not at first — `display:flex` outranks the `hidden` attribute).
