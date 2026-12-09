const port = Number(process.argv[2]);
const urls = process.argv.slice(3);

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
async function json(path) {
  const response = await fetch(`http://127.0.0.1:${port}${path}`);
  return response.json();
}
function connect(url) {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(url);
    socket.addEventListener('open', () => resolve(socket), { once: true });
    socket.addEventListener('error', reject, { once: true });
  });
}
function command(socket, method, params = {}) {
  const id = Math.floor(Math.random() * 2 ** 31);
  return new Promise((resolve, reject) => {
    const onMessage = event => {
      const message = JSON.parse(event.data);
      if (message.id !== id) return;
      socket.removeEventListener('message', onMessage);
      if (message.error) reject(new Error(JSON.stringify(message.error)));
      else resolve(message.result);
    };
    socket.addEventListener('message', onMessage);
    socket.send(JSON.stringify({ id, method, params }));
  });
}
async function evaluate(socket, expression) {
  const result = await command(socket, 'Runtime.evaluate', {
    expression,
    returnByValue: true,
    awaitPromise: true,
  });
  return result.result?.value;
}

let pages;
for (let attempt = 0; attempt < 80; attempt++) {
  try {
    pages = (await json('/json')).filter(page => page.type === 'page' && page.url.startsWith('file://'));
    if (pages.length >= urls.length && pages.every(page => page.webSocketDebuggerUrl)) break;
  } catch (_) {}
  await sleep(250);
}
if (!pages || pages.length < urls.length) throw new Error(`expected ${urls.length} Helium pages, got ${pages?.length ?? 0}`);
pages = pages.slice(0, urls.length);
const sockets = await Promise.all(pages.map(page => connect(page.webSocketDebuggerUrl)));
await Promise.all(sockets.map(socket => command(socket, 'Runtime.enable')));
await Promise.all(sockets.map(socket => command(socket, 'Emulation.setDeviceMetricsOverride', {
  width: 980,
  height: 942,
  deviceScaleFactor: 2,
  mobile: false,
})));

let observations;
for (let attempt = 0; attempt < 80; attempt++) {
  observations = await Promise.all(sockets.map(socket => evaluate(socket, `JSON.stringify({id:window.lumenFixtureId,complete:window.lumenWorkloadComplete===true,width:innerWidth,height:innerHeight,dpr:devicePixelRatio})`)));
  const parsed = observations.map(value => JSON.parse(value));
  if (parsed.length === urls.length && parsed.every(item => item.complete && item.id)) {
    observations = parsed;
    break;
  }
  await sleep(250);
}
if (!observations.every(item => item.complete && item.id)) {
  console.error('Helium observations:', JSON.stringify(observations));
  throw new Error('Helium workload did not complete all ten fixtures');
}

const browserSocket = await connect((await json('/json/version')).webSocketDebuggerUrl);
const targetIndex = Math.min(1, pages.length - 1);
const started = performance.now();
await command(browserSocket, 'Target.activateTarget', { targetId: pages[targetIndex].id });
const input = await evaluate(sockets[targetIndex], `(() => { const e=document.getElementById('draft'); e.value='probe'; e.dispatchEvent(new Event('input',{bubbles:true})); return e.value === 'probe'; })()`);
const latency = performance.now() - started;
await sleep(2000);
process.stdout.write(`HELIUM_READY ${JSON.stringify({pages: observations, switch_latency_ms: latency})}\n`);
await sleep(1000);
for (const page of pages.slice(1)) await command(browserSocket, 'Target.closeTarget', { targetId: page.id });
process.stdout.write('HELIUM_AFTER_CLOSE\n');
await sleep(4000);
process.exit(input ? 0 : 2);
