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
    print(name, js('''const e = document.querySelector('.panel, #sheet'), c = e && getComputedStyle(e), q = e?.getBoundingClientRect();
      return JSON.stringify([document.visibilityState, document.hasFocus(), innerWidth, innerHeight, scrollY, e?.className, c?.opacity, c?.transform, c?.visibility, q && [q.x, q.y, q.width, q.height].map(Math.round),
        document.getAnimations().slice(0, 5).map(a => [a.animationName || a.transitionProperty, a.playState, Math.round(a.currentTime)]), e?.innerText.slice(0, 80)])'''), flush=True)
    subprocess.run(['osascript', '-e', 'tell application "Safari" to activate'], timeout=10, check=False); time.sleep(1)
    subprocess.run(['screencapture', '-x', 'scr.png'], check=False); subprocess.run(['sips', '-s', 'format', 'jpeg', '-s', 'formatOptions', '50', '-Z', '1300', 'scr.png', '--out', 'scr.jpg'], stdout=subprocess.DEVNULL)
    u = base64.b64encode(open('scr.jpg', 'rb').read()).decode(); [print('PIC', 'scr' + name, u[i:i + 2000]) for i in range(0, len(u), 2000)]
    open(name + '.png', 'wb').write(base64.b64decode(rq('GET', s + '/screenshot')))
    subprocess.run(['sips', '-s', 'format', 'jpeg', '-s', 'formatOptions', '55', '-Z', '1300', name + '.png', '--out', name + '.jpg'], stdout=subprocess.DEVNULL)
    t = base64.b64encode(open(name + '.jpg', 'rb').read()).decode()
    print('PIC', name, 'begin'); [print('PIC', name, t[i:i + 2000]) for i in range(0, len(t), 2000)]
rq('POST', s + '/window/rect', {'width': 1000, 'height': 700, 'x': 0, 'y': 0})
def pic(name):
    import base64
    subprocess.run(['osascript', '-e', 'tell application "Safari" to activate'], timeout=10, check=False); time.sleep(1.5)
    subprocess.run(['screencapture', '-x', 'scr.png']); subprocess.run(['sips', '-s', 'format', 'jpeg', '-s', 'formatOptions', '40', '-Z', '700', 'scr.png', '--out', 'scr.jpg'], stdout=subprocess.DEVNULL)
    u = base64.b64encode(open('scr.jpg', 'rb').read()).decode(); [print('PIC', name, u[i:i + 2000]) for i in range(0, len(u), 2000)]
go = lambda u: (rq('POST', s + '/url', {'url': u}), time.sleep(2))
CARD = '<h1>Simple page</h1><button>Button</button><div style="background:#fff;border-radius:18px;padding:20px;margin:20px">Card</div>'
import urllib.parse
go('data:text/html,' + urllib.parse.quote('<body style="background:#2f98a6">' + CARD)); pic('c1plain')
go('data:text/html,' + urllib.parse.quote('<style>html,body{height:100%;overflow:hidden}</style><body style="background:#2f98a6">' + CARD)); pic('c2hidden')
go('http://localhost:8080/text.js'); pic('c3text')
css = lambda c: js("document.head.insertAdjacentHTML('beforeend', '<style>" + c + "</style>')")
for name, c in [('g0', ''), ('g1trans', '*{transition:none!important;animation:none!important}'), ('g2over', 'html,body{overflow:visible!important}'), ('g3main', '#main{overflow:visible!important}#top{z-index:auto!important}'),
                ('g4height', 'html,body{height:auto!important}'), ('g5all', 'html,body,#main{overflow:visible!important;height:auto!important;display:block!important}*{transition:none!important;animation:none!important;box-shadow:none!important}')]:
    go('http://localhost:8080/'); css(c); time.sleep(1); pic(name)
rq('DELETE', s)
