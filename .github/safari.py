# Temporary: play a few weeks in Safari on a Mac, and print the pictures in the log.
import json, subprocess, time, urllib.request
def rq(method, path, body=None):
    r = urllib.request.Request('http://localhost:4444' + path, method=method, data=None if body is None else json.dumps(body).encode(), headers={'Content-Type': 'application/json'})
    try: return json.load(urllib.request.urlopen(r, timeout=60))['value']
    except urllib.error.HTTPError as e: print('HTTP', e.code, e.read()[:500]); raise
subprocess.Popen(['safaridriver', '-p', '4444']); time.sleep(3)
for k in range(4):
    try: s = '/session/' + rq('POST', '/session', {'capabilities': {'alwaysMatch': {'browserName': 'safari'}}})['sessionId']; break
    except Exception as e: print('again', e, flush=True); subprocess.run(['pkill', '-x', 'Safari']); time.sleep(3)
js = lambda code: rq('POST', s + '/execute/sync', {'script': code, 'args': []})
def shot(name):
    import base64
    open(name + '.png', 'wb').write(base64.b64decode(rq('GET', s + '/screenshot')))
    subprocess.run(['sips', '-s', 'format', 'jpeg', '-s', 'formatOptions', '55', '-Z', '1300', name + '.png', '--out', name + '.jpg'], stdout=subprocess.DEVNULL)
    t = base64.b64encode(open(name + '.jpg', 'rb').read()).decode()
    print('PIC', name, 'begin'); [print('PIC', name, t[i:i + 2000]) for i in range(0, len(t), 2000)]
rq('POST', s + '/window/rect', {'width': 1500, 'height': 900, 'x': 0, 'y': 0})
rq('POST', s + '/url', {'url': 'http://localhost:8080/'}); time.sleep(2)
print('agent', js('return navigator.userAgent'))
js("localStorage.setItem('helped','1'); localStorage.setItem('name','Ana'); localStorage.setItem('lang','1')")
rq('POST', s + '/url', {'url': 'http://localhost:8080/'}); time.sleep(2)
js("window.errs=[]; addEventListener('error', e => errs.push(e.message)); addEventListener('unhandledrejection', e => errs.push(String(e.reason)))")
shot('home')
js("document.querySelector('[data-do=create]').click()"); time.sleep(2); shot('room')
js("send({ m: 'settings', s: { ...S.set, secs: 0, rounds: 8, bots: 7 } })"); time.sleep(1)
js("document.querySelector('[data-do=start]').click()"); time.sleep(2); shot('draft')
STEP = """
const t = S?.table; if (!t) return 'none'; const g = t.game, r = t.phase + ' ' + g.round;
if (t.phase === 'draft') { [...document.querySelectorAll('[data-do^="theme:"],[data-do^="draft:"]')].find(e => !e.disabled)?.click(); return r; }
if (t.phase === 'over') return 'over';
if (t.phase === 'report') { DO.next?.(); return r; }
const pick = [...document.querySelectorAll('#sheet [data-do^="pick:"]')];
if (pick.length) { pick.slice(0, 15).filter((_, i) => i % 5 === 0).forEach(e => document.querySelector(`#sheet [data-do="${e.dataset.do}"]`)?.click()); document.querySelector('[data-do=bonesok]')?.click(); return r + ' bones'; }
if (facing()) { const m = [...document.querySelectorAll('#sheet [data-do]:not([disabled])')].filter(e => !/^(close|bridge)/.test(e.dataset.do)); (m.find(e => /sorry|answer:\\d+:0|visit:0|keep:1|confess/.test(e.dataset.do)) || m[0])?.click(); return r + ' face'; }
if (!t.ready[g.me]) { if (window.wait !== g.round) { window.wait = g.round; return 'PLAN ' + g.round; } DO.ready(); } return r;"""
last, t0 = '', time.time()
while time.time() - t0 < 150:
    x = js(STEP)
    if x != last: print(x, flush=True)
    last = x
    if x == 'PLAN 3': shot('plan')
    if x == 'over': break
    time.sleep(.15)
time.sleep(2); shot('over'); print('errors', js('return errs')); print('games', urllib.request.urlopen('http://localhost:8080/games').read().decode())
rq('DELETE', s)
