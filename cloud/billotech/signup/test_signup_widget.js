// Tests the paste-in signup widget's logic in a real browser.
// fetch() is stubbed, so this needs no key and touches no network.
const { chromium } = require('playwright');
const fs = require('fs');

const WIDGET = '/home/user/billotech/cloud/billotech/signup/billo-signup.html';

function page(widgetHtml, stub) {
  return `<!doctype html><html><body>
    <div class="btx-signup" data-slug="billo-clip"></div>
    <script>
      window.__calls = [];
      window.fetch = function (url, opts) {
        window.__calls.push({ url: url, body: JSON.parse(opts.body), headers: opts.headers });
        return Promise.resolve(${stub});
      };
    </script>
    ${widgetHtml.replace('REPLACE_WITH_PUBLISHABLE_KEY', 'test_key_not_real')}
  </body></html>`;
}

const OK   = `{ json: function () { return Promise.resolve({ ok: true,  message: 'You are on the list.' }); } }`;
const BAD  = `{ json: function () { return Promise.resolve({ ok: false, error: 'that does not look like an email address' }); } }`;
const JUNK = `{ json: function () { return Promise.reject(new Error('not json')); } }`;

(async () => {
  const widget = fs.readFileSync(WIDGET, 'utf8');
  const browser = await chromium.launch();
  const results = [];
  const check = (name, pass, detail) => results.push({ name, pass, detail });

  // --- case 1: server accepts -------------------------------------------
  {
    const p = await browser.newPage();
    await p.setContent(page(widget, OK));
    await p.fill('input[type=email]', 'someone@example.com');
    await p.click('button');
    await p.waitForSelector('.btx-status[data-state=ok]', { timeout: 3000 });

    const status = await p.textContent('.btx-status');
    const formHidden = await p.locator('form').isHidden();
    const calls = await p.evaluate(() => window.__calls);

    check('success shows the server message', status.includes('on the list'), status);
    check('form hides after success', formHidden, 'hidden=' + formHidden);
    check('sends p_slug from data-slug', calls[0].body.p_slug === 'billo-clip', JSON.stringify(calls[0].body));
    check('sends apikey header', !!calls[0].headers.apikey, Object.keys(calls[0].headers).join(','));
    check('posts to the rpc endpoint', /\/rest\/v1\/rpc\/billotech_signup$/.test(calls[0].url), calls[0].url);
    await p.close();
  }

  // --- case 2: server rejects with HTTP 200 (the correctness trap) -------
  {
    const p = await browser.newPage();
    await p.setContent(page(widget, BAD));
    await p.fill('input[type=email]', 'nope');
    await p.click('button');
    await p.waitForSelector('.btx-status[data-state=err]', { timeout: 3000 });

    const status = await p.textContent('.btx-status');
    const disabled = await p.locator('button').isDisabled();
    const formHidden = await p.locator('form').isHidden();

    check('ok:false surfaces as an error despite HTTP 200', status.includes('does not look like'), status);
    check('button re-enabled so user can retry', !disabled, 'disabled=' + disabled);
    check('form stays visible on rejection', !formHidden, 'hidden=' + formHidden);
    await p.close();
  }

  // --- case 3: unparseable response --------------------------------------
  {
    const p = await browser.newPage();
    await p.setContent(page(widget, JUNK));
    await p.fill('input[type=email]', 'someone@example.com');
    await p.click('button');
    await p.waitForSelector('.btx-status[data-state=err]', { timeout: 3000 });
    const status = await p.textContent('.btx-status');
    const disabled = await p.locator('button').isDisabled();
    check('bad response degrades to a retryable message', status.includes('Could not reach'), status);
    check('button re-enabled after bad response', !disabled, 'disabled=' + disabled);
    await p.close();
  }

  // --- case 4: double-submit guard ---------------------------------------
  {
    const p = await browser.newPage();
    await p.setContent(page(widget, OK));
    await p.fill('input[type=email]', 'someone@example.com');
    await p.evaluate(() => {
      const b = document.querySelector('.btx-signup button');
      b.click(); b.click(); b.click();
    });
    await p.waitForTimeout(400);
    const calls = await p.evaluate(() => window.__calls.length);
    check('three rapid clicks send exactly one request', calls === 1, 'requests=' + calls);
    await p.close();
  }

  // --- case 5: empty submit sends nothing --------------------------------
  {
    const p = await browser.newPage();
    await p.setContent(page(widget, OK));
    await p.click('button');
    await p.waitForTimeout(200);
    const calls = await p.evaluate(() => window.__calls.length);
    check('empty field sends no request', calls === 0, 'requests=' + calls);
    await p.close();
  }

  // --- case 6: unconfigured key is caught before any request -------------
  {
    const p = await browser.newPage();
    await p.setContent(`<!doctype html><html><body><div class="btx-signup"></div>
      <script>window.__calls=[];window.fetch=function(){window.__calls.push(1);
        return Promise.resolve(${OK});};</script>${widget}</body></html>`);
    await p.fill('input[type=email]', 'someone@example.com');
    await p.click('button');
    await p.waitForTimeout(200);
    const calls = await p.evaluate(() => window.__calls.length);
    const status = await p.textContent('.btx-status');
    check('placeholder key blocks the request', calls === 0 && status.includes('not configured'), status);
    await p.close();
  }

  await browser.close();

  let failed = 0;
  for (const r of results) {
    if (!r.pass) failed++;
    console.log(`${r.pass ? 'PASS' : 'FAIL'}  ${r.name}${r.pass ? '' : '  <- ' + r.detail}`);
  }
  console.log(`\n${results.length - failed}/${results.length} passed`);
  process.exit(failed ? 1 : 0);
})();
