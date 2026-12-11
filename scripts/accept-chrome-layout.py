#!/usr/bin/env python3
"""Installed Wayland geometry acceptance. Uses only a disposable HOME.
Run after scripts/install-user.sh; requires Hyprland, gtk-launch, grim.
The opt-in native probe records GTK logical bounds relative to the window;
DOM rectangles are translated by their WebView origin (same logical units).
"""
import json, os, pathlib, subprocess, tempfile, time, signal
ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/layout-regression'
OUT.mkdir(parents=True, exist_ok=True)
TOOLBAR = 44  # comfortable density
p = pathlib.Path(tempfile.mkdtemp(prefix='lumen-layout-accept-'))
state = p / '.local/state/lumen-browser/lumen-browser-state.json'
state.parent.mkdir(parents=True)
url = (ROOT / 'fixtures/page-a.html').as_uri()
state.write_text(json.dumps({'session': {'active': 0, 'next_id': 2, 'tabs': [{'id':1, 'title':'Fixture A', 'url':url, 'scroll_y':0, 'form_state':''}]}, 'preferences': {'layout':'vertical', 'sidebar_side':'left', 'sidebar_width':180, 'sidebar_collapsed_width':36, 'sidebar_collapsed':False, 'sidebar_hover':True, 'transparency':True}}))
env = os.environ.copy()
env.update(HOME=str(p), XDG_CONFIG_HOME=str(p/'config'), XDG_CACHE_HOME=str(p/'cache'), XDG_STATE_HOME=str(p/'state'), XDG_DATA_HOME=str(pathlib.Path.home()/'.local/share'), LUMEN_TRACE_POINTER="1", LUMEN_LAYOUT_PROBE=str(p/'bounds.json'))
def clients(): return json.loads(subprocess.check_output(['hyprctl','clients','-j']))
def lua(code):
    result = subprocess.check_output(['hyprctl','repl', code], text=True)
    assert not result.startswith('error:'), result

def command(value):
    (p/'bounds.command').write_text(json.dumps(value))
    time.sleep(.5)
def park():
    # Park over the page, not a screen corner: Omarchy's Exposé hot corner would
    # otherwise open an overlay and swallow the pointer events under test.
    monitor=json.loads(subprocess.check_output(['hyprctl','monitors','-j']))[0]
    lua(f'hl.dispatch(hl.dsp.cursor.move({{x={round(monitor["width"]/monitor["scale"]/2)},y={round(monitor["height"]/monitor["scale"]/2)}}}))')
def pref(key,value): command({'type':'setPreference','key':key,'value':value})
def bounds(): return json.loads((p/'bounds.json').read_text())
def named(a,name): return next(v for v in a if v['name']==name)
def descendant(a,v,parent):
    while v['id']:
        if v['parent']==parent: return True
        v=a[v['parent']]
    return False
samples=[]
def check(label):
    park()
    time.sleep(.8)
    assert pathlib.Path(f'/proc/{pid}').exists(), f'browser exited during {label}'
    a=bounds(); h=named(a,'lumen-toolbar-host'); rail=named(a,'lumen-sidebar-host'); settings=named(a,'lumen-settings-host')
    assert h['visible'] and h['height']==TOOLBAR, (label,h)
    assert rail['visible'] and rail['y']==settings['y']==h['y']+TOOLBAR, (label,rail,settings)
    assert rail['height']==settings['height']==a[0]['height']-settings['y'], (label,a[0],settings)
    assert settings['visible'] and settings['width'] > 100, (label,settings)
    dom=[]
    for i,host in enumerate([h,rail,settings]):
        d=json.loads((p/f'bounds.dom{i}').read_text()); r=d['root']; web=next(v for v in a if v['type']=='WebKitWebView' and descendant(a,v,host['id']))
        assert web['visible'] and web['width'] > 100 and web['height'] >= TOOLBAR if i == 0 else True
        r['x']+=web['x'];r['y']+=web['y'];dom.append(d)
    assert dom[0]['root']['height']==TOOLBAR
    assert dom[2]['root']['y']==settings['y'] and dom[2]['root']['height']==settings['height']
    assert dom[0]['address']==url, 'Settings must retain the active page URL'
    snapshot={'label':label,'native':a,'dom':dom,'client':next(c for c in clients() if c['pid']==pid)}
    samples.append(snapshot);(OUT/(label+'.json')).write_text(json.dumps(snapshot,indent=2))
    print(label, 'window',a[0]['width'],a[0]['height'],'header',h['x'],h['y'],h['width'],h['height'],'rail',rail['width'],'content',settings['x'],settings['y'],settings['width'],settings['height'],flush=True)
    return a
pid=None
try:
    subprocess.run(['gtk-launch','lumen-browser'],env=env,stdout=open(p/'launcher.log','w'),stderr=subprocess.STDOUT,check=True)
    for _ in range(100):
        for c in clients():
            try:
                if b'HOME='+str(p).encode()+b'\0' in pathlib.Path(f"/proc/{c['pid']}/environ").read_bytes(): pid=c['pid']; address=c['address'];break
            except (OSError,KeyError): pass
        if pid and (p/'bounds.dom0').exists(): break
        time.sleep(.1)
    assert pid
    lua(f'hl.dispatch(hl.dsp.focus({{window="address:{address}"}}))')
    park()
    time.sleep(2)
    command({'type':'openSettings'});pref('sidebarCollapsed',True)
    a=check('tiled-translucent');assert named(a,'lumen-sidebar-host')['width']==36
    pref('transparency',False);b=check('tiled-opaque')
    pref('transparency',True);c=check('tiled-restored')
    for n in ['lumen-toolbar-host','lumen-settings-host','lumen-sidebar-host']:
        assert [(named(x,n)['width'],named(x,n)['height']) for x in [a,b,c]].count((named(a,n)['width'],named(a,n)['height']))==3
    lua(f'hl.dispatch(hl.dsp.window.float({{action="on",window="address:{address}"}}))')
    for height in [700,950]:
        lua(f'hl.dispatch(hl.dsp.window.resize({{x=900,y={height},window="address:{address}"}}))');time.sleep(2)
        a=check('floating-'+str(height));assert a[0]['height']==height, a[0]
    pref('sidebarCollapsed',False)
    # Trigger a collapse and immediately resize during its native 16ms animation.
    (p/'bounds.command').write_text(json.dumps({'type':'setPreference','key':'sidebarCollapsed','value':True}))
    time.sleep(.03)
    lua(f'hl.dispatch(hl.dsp.window.resize({{x=900,y=800,window="address:{address}"}}))')
    animation=[]
    for _ in range(20):
        a=bounds();h=named(a,'lumen-toolbar-host');body=named(a,'lumen-settings-host')
        assert h['height']==TOOLBAR and body['y']==TOOLBAR
        animation.append({'windowHeight':a[0]['height'],'railWidth':named(a,'lumen-sidebar-host')['width'],'headerHeight':h['height'],'contentY':body['y']})
        time.sleep(.02)
    (OUT/'animation.json').write_text(json.dumps(animation,indent=2))
    check('resize-during-collapse')
    lua(f'hl.dispatch(hl.dsp.window.resize({{x=900,y=950,window="address:{address}"}}))');time.sleep(2);check('final-translucent')
    lua(f'hl.dispatch(hl.dsp.focus({{window="address:{address}"}}))')
    pointer = os.environ.get('LUMEN_VIRTUAL_POINTER')
    if pointer:
        c=next(c for c in clients() if c['pid']==pid)
        monitor=json.loads(subprocess.check_output(['hyprctl','monitors','-j']))[0]
        subprocess.run([pointer,str(c['at'][0]+250),str(c['at'][1]+150),str(round(monitor['width']/monitor['scale'])),str(round(monitor['height']/monitor['scale']))],check=True)
    (p/'bounds.command').write_text('focus-settings');time.sleep(.5)
    page_down_before=json.loads((p/'bounds.dom2').read_text())['scrollTop']
    subprocess.run(['wtype','-k','Page_Down'],check=True);time.sleep(.5)
    page_down_after=json.loads((p/'bounds.dom2').read_text())['scrollTop']
    if page_down_before == 0 and page_down_after == 0:
        # The redesigned settings page fits at 950px; verify scrolling at a short window instead.
        lua(f'hl.dispatch(hl.dsp.window.resize({{x=900,y=500,window="address:{address}"}}))');time.sleep(1)
        (p/'bounds.command').write_text('focus-settings-500');time.sleep(.4)
        subprocess.run(['wtype','-k','Page_Down'],check=True);time.sleep(.5)
        assert json.loads((p/'bounds.dom2').read_text())['scrollTop'] > 0
        subprocess.run(['wtype','-k','Page_Up','-k','Page_Up'],check=True);time.sleep(.5)
        assert json.loads((p/'bounds.dom2').read_text())['scrollTop'] == 0
        lua(f'hl.dispatch(hl.dsp.window.resize({{x=900,y=950,window="address:{address}"}}))');time.sleep(1)
    else:
        assert page_down_after > 0
        subprocess.run(['wtype','-k','Page_Up','-k','Page_Up'],check=True);time.sleep(.5)
        assert json.loads((p/'bounds.dom2').read_text())['scrollTop'] == 0
    c=next(c for c in clients() if c['pid']==pid)
    pointer = os.environ.get('LUMEN_VIRTUAL_POINTER')
    if pointer:
        monitor = json.loads(subprocess.check_output(['hyprctl','monitors','-j']))[0]
        subprocess.run([pointer,str(c['at'][0]+c['size'][0]-36),str(c['at'][1]+28),str(round(monitor['width']/monitor['scale'])),str(round(monitor['height']/monitor['scale']))],check=True)
        time.sleep(.5)
        assert 'command=OpenMenu' in (p/'launcher.log').read_text()
        subprocess.run(['wtype','-k','Escape'],check=True);time.sleep(.4)
    # Minimal Lumen: both chrome surfaces hide completely (0 visible pixels) and return on edge hover.
    command({'type':'closeSettings'});time.sleep(.5)
    c=next(c for c in clients() if c['pid']==pid)
    pref('minimalChrome',True);time.sleep(1)
    if pointer:
        monitor=json.loads(subprocess.check_output(['hyprctl','monitors','-j']))[0]
        width=str(round(monitor['width']/monitor['scale']));height=str(round(monitor['height']/monitor['scale']))
        subprocess.run([pointer,str(c['at'][0]+500),str(c['at'][1]+300),width,height],check=True)
        time.sleep(1)
    park();time.sleep(1)
    a=bounds()
    assert not named(a,'lumen-toolbar-host')['visible'], named(a,'lumen-toolbar-host')
    assert not named(a,'lumen-sidebar-host')['visible'], named(a,'lumen-sidebar-host')
    if pointer:
        monitor=json.loads(subprocess.check_output(['hyprctl','monitors','-j']))[0]
        width=str(round(monitor['width']/monitor['scale']));height=str(round(monitor['height']/monitor['scale']))
        def hover(x,y):
            subprocess.run([pointer,str(c['at'][0]+x),str(c['at'][1]+y),width,height],check=True)
            time.sleep(1)
        hover(300,2)
        h=named(bounds(),'lumen-toolbar-host')
        assert h['visible'] and h['height']==TOOLBAR, h
        subprocess.run(['wtype','-k','Escape'],check=True);time.sleep(.5)
        hover(2,200)
        s=named(bounds(),'lumen-sidebar-host')
        assert s['visible'] and s['width']==180, s
        hover(500,300)
        a=bounds()
        assert not named(a,'lumen-toolbar-host')['visible'] and not named(a,'lumen-sidebar-host')['visible']
    pref('minimalChrome',False);time.sleep(1)
    subprocess.run(['grim','-g',f"{c['at'][0]},{c['at'][1]} {c['size'][0]}x{c['size'][1]}",str(OUT/'complete-window.png')],check=True)
    assert json.loads(state.read_text())['preferences']['sidebar_collapsed_width']==36
    print('PASS: launcher, tiled/floating bounds, translucency, sidebar resize, active-tab address',flush=True)
finally:
    if pid: os.kill(pid,signal.SIGTERM)
    print('Disposable evidence:',p,flush=True)
