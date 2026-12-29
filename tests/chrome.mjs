// Exercise only a disposable Chrome profile and a local file through the
// debugging pipe. No open debugging port, key injection, or clipboard access.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { once } from 'node:events';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { setTimeout as pause } from 'node:timers/promises';

const profile = mkdtempSync(join(tmpdir(), 'uchitsugi-chrome-'));
const child = spawn('google-chrome', [
  '--headless','--disable-gpu','--disable-background-networking','--disable-component-update',
  '--no-first-run','--disable-extensions','--disable-sync','--no-default-browser-check',
  '--user-data-dir=' + profile, '--remote-debugging-pipe', 'about:blank',
], {stdio:['ignore','ignore','inherit','pipe','pipe']});
const exited = once(child, 'exit');
let index = 0, buffer = '', sessionId;
const pending = new Map();
const errors = [], remote = [];
child.stdio[4].setEncoding('utf8').on('data', chunk => {
  buffer += chunk;
  let n;
  while ((n = buffer.indexOf('\0')) >= 0) {
    const reply = JSON.parse(buffer.slice(0, n));
    buffer = buffer.slice(n + 1);
    if (reply.method === 'Runtime.exceptionThrown') errors.push(reply.params.exceptionDetails.text);
    if (reply.method === 'Network.requestWillBeSent' && /^(https?|wss?):/.test(reply.params.request.url))
      remote.push(reply.params.request.url);
    if (pending.has(reply.id)) pending.get(reply.id)(reply);
  }
});
function call(method, params = {}, timeout = 12000) {
  const id = ++index;
  return new Promise((resolve, reject) => {
    const alarm = setTimeout(() => { pending.delete(id); reject(Error(method + ' timed out')); }, timeout);
    pending.set(id, reply => {
      clearTimeout(alarm);
      pending.delete(id);
      if (reply.error) reject(Error(method + ': ' + reply.error.message));
      else resolve(reply.result);
    });
    child.stdio[3].write(JSON.stringify({id, method, params, sessionId}) + '\0');
  });
}
async function js(expression) {
  const {result, exceptionDetails} = await call('Runtime.evaluate',
    {expression, returnByValue:true, awaitPromise:true});
  assert.ok(!exceptionDetails, result.description || expression);
  return result.value;
}
async function waitFor(expression) {
  for (let i = 0; i < 120; i++) {
    if (await js(expression)) return;
    await pause(50);
  }
  throw Error(expression + ' did not become true: ' + await js('document.body.innerText.slice(0,300)'));
}
async function press(key, code) {
  for (const type of ['rawKeyDown','keyUp'])
    await call('Input.dispatchKeyEvent', {type, key, code:key, windowsVirtualKeyCode:code});
}
try {
  // Wait for Chrome itself before starting the per-action timers. A cold
  // hosted runner may still be initializing its profile after 12 seconds.
  const {product} = await call('Browser.getVersion', {}, 45000);
  console.log('Connected to', product);
  const {targetInfos} = await call('Target.getTargets');
  const {targetId} = targetInfos.find(t => t.type === 'page' && t.url === 'about:blank')
    ?? await call('Target.createTarget', {url:'about:blank'});
  ({sessionId} = await call('Target.attachToTarget', {targetId,flatten:true}));
  for (const name of ['Page','Runtime','Network']) await call(name + '.enable');
  await call('Network.emulateNetworkConditions', {offline:true, latency:0,downloadThroughput:0,uploadThroughput:0});
  await call('Page.navigate', {url:pathToFileURL('dist/web/Uchitsugi.html').href});
  await waitFor('document.querySelector("#demo")?.hidden === false');
  await js('document.querySelector("#raw").focus()');
  for (const text of 'lambda') await call('Input.insertText', {text});
  const result = 'document.querySelector("#converted").textContent';
  assert.equal(await js(result), 'AWS Lambda');
  await press('F6',117);
  assert.equal(await js(result), 'Lambda');
  await press('F6',117);
  assert.equal(await js(result), 'lambda');
  await call('Input.insertText', {text:'de'});
  assert.equal(await js(result), 'lambdaで');
  await press('Backspace',8);
  assert.equal(await js('document.querySelector("#raw").value'), 'lambdad');
  await call('Input.insertText', {text:'e'});
  await press('F7',118);
  assert.equal(await js(result), 'AWS Lambdaで');
  await press('F10',121);
  assert.equal(await js(result), 'lambdade');
  await press('F10',121);
  await press('Enter',13);
  assert.match(await js('document.querySelector("#result").textContent'), /確定結果が例と一致/);
  assert.equal(await js('document.querySelector("#raw").value'), '');
  await js('document.querySelector("#replay").click()');
  await waitFor('document.querySelector("#raw").value === "lambdade"');
  assert.equal(await js(result), 'AWS Lambdaで');
  await press('Escape',27);
  assert.equal(await js('document.querySelector("#raw").value'), '');
  // Exercise every example through the actual picker and the editable
  // field, including long cloud names and case-sensitive measurements.
  await call('Emulation.setDeviceMetricsOverride', {width:360,height:800,deviceScaleFactor:1,mobile:false});
  const count = await js('document.querySelector("#example").options.length');
  assert.equal(count, 20);
  for (let i = count - 1; i >= 0; --i) {
    const {keys, text} = await js(`(() => {
      const picker = document.querySelector('#example');
      picker.selectedIndex = ${i};
      picker.dispatchEvent(new Event('change'));
      document.querySelector('#raw').focus();
      return {...picker.selectedOptions[0].dataset};
    })()`);
    await call('Input.insertText', {text:keys});
    assert.equal(await js('document.querySelector("#raw").value'), keys);
    assert.equal(await js('document.documentElement.scrollWidth <= window.innerWidth'), true, keys);
    await press('Enter',13);
    assert.equal(await js(result), text, keys);
    assert.match(await js('document.querySelector("#result").textContent'), /確定結果が例と一致/);
  }
  console.log('Chrome offline: verified', count, 'examples with the picker at 360px');
  // The verification tab listens for browser-generated composition events.
  // Chrome supplies the synthetic composition, independently of Uchitsugi.
  await js('document.querySelector("#imeTab").click(); document.querySelector("#editor").focus()');
  await call('Input.imeSetComposition', {text:'AWS Lambdaで',selectionStart:11,selectionEnd:11});
  assert.equal(await js('document.querySelector("#hostStatus").textContent'), '変換中です');
  await call('Input.insertText', {text:'AWS Lambdaで'});
  await waitFor('document.querySelector("#hostStatus").textContent.includes("一致を確認")');
  assert.equal(await js('document.querySelector("#editor").value'), 'AWS Lambdaで');
  await js('document.querySelector("#reset").click()');
  assert.equal(await js('document.querySelector("#editor").value'), '');
  for (const width of [360, 1120]) {
    await call('Emulation.setDeviceMetricsOverride', {width,height:800,deviceScaleFactor:1,mobile:false});
    for (const tab of ['demoTab','imeTab']) {
      await js("document.getElementById('" + tab + "').click()");
      assert.equal(await js('document.documentElement.scrollWidth <= window.innerWidth'), true);
    }
  }
  assert.deepEqual(errors, []);
  assert.deepEqual(remote, []);
  console.log('Chrome offline: typing, candidates, commit, replay, synthetic IME events and layout passed');
} finally {
  if (child.exitCode == null) {
    sessionId = undefined;
    await call('Browser.close').catch(() => child.kill());
  }
  await exited;
  rmSync(profile, {recursive:true, force:true, maxRetries:3});
}
