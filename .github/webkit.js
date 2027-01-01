// Temporary: a whole game with Safari's engine, on a computer and an iPhone.
const { webkit, devices } = require('playwright'), fs = require('fs');
const STEP = `(() => { ${fs.readFileSync(__dirname + '/safari.py', 'utf8').split('STEP = """')[1].split('"""')[0].replaceAll('\\\\', '\\')} })()`;
(async () => {
  const b = await webkit.launch();
  await Promise.all([['pc', { viewport: { width: 1500, height: 850 } }], ['iphone', devices['iPhone 14']]].map(async ([n, o]) => {
    const c = await b.newContext({ ...o, locale: 'fr' }); await c.addInitScript(() => { localStorage.setItem('helped', '1'); localStorage.setItem('name', 'Ana'); });
    const p = await c.newPage(); p.on('pageerror', e => console.log(n, 'FAIL', e.message)); p.on('console', m => m.type() === 'error' && console.log(n, 'console', m.text()));
    const shot = async x => { const t = (await p.screenshot({ type: 'jpeg', quality: 50, scale: 'css' })).toString('base64'); for (let i = 0; i < t.length; i += 2000) console.log('PIC', n + x, t.slice(i, i + 2000)); };
    await p.goto('http://localhost:8080/'); await p.waitForTimeout(1000); await shot('home');
    await p.click('[data-do=create]'); await p.waitForTimeout(800); await shot('room');
    await p.evaluate(() => send({ m: 'settings', s: { ...S.set, secs: 0, rounds: 8, bots: 7 } })); await p.waitForTimeout(500);
    await p.click('[data-do=start]'); await p.waitForTimeout(1500); await shot('draft');
    let last = ''; const t0 = Date.now();
    while (Date.now() - t0 < 90000) {
      const x = await p.evaluate(STEP); if (x !== last) console.log(n, x); last = x;
      if (x === 'PLAN 3') { await shot('plan'); await p.click('[data-do="page:field"], #acts button').catch(e => console.log(n, 'FAIL', e.message)); await p.waitForTimeout(600); await shot('page'); await p.evaluate(() => DO.close?.()); }
      if (x === 'over') break; await p.waitForTimeout(100);
    }
    await p.waitForTimeout(1500); await shot('over');
  })); await b.close();
})();
