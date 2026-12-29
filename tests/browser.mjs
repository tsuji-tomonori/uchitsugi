// Only the trial's WebAssembly and synthetic cases. No server, sockets or dependencies.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';

const read = file => readFileSync(file, 'utf8');
assert.equal(read('dist/web/NOTICES/uchitsugi.cdx.json'), read('target/notices/uchitsugi.cdx.json'));
const html = read('dist/web/Uchitsugi.html');
const script = html.split('<script>')[1].split('</script>')[0];
const sha = createHash('sha256').update(script).digest('base64');
assert.ok(html.includes("script-src 'sha256-" + sha + "' 'wasm-unsafe-eval'"));
assert.ok(html.includes("connect-src 'none'"));
assert.doesNotMatch(html, /<(?:script|iframe|img|link|audio|video)[^>]+(?:src|href)\s*=/i);
assert.doesNotMatch(script, /\b(?:localStorage|indexedDB|sessionStorage|fetch|XMLHttpRequest|WebSocket|sendBeacon)\b/);
const bytes = Buffer.from(html.match(/id="binary">([A-Za-z0-9/+=]+)<\/script>/)[1], 'base64');
const module = new WebAssembly.Module(bytes);
assert.deepEqual(WebAssembly.Module.imports(module), []);
const api = new WebAssembly.Instance(module, {}).exports;
function send(event) {
  const encoded = Buffer.from(JSON.stringify(event));
  assert.ok(encoded.length <= 512);
  const ptr = api.trial_input();
  new Uint8Array(api.memory.buffer, ptr, encoded.length).set(encoded);
  const offset = api.trial_event(encoded.length);
  const output = Buffer.from(api.memory.buffer, offset, api.trial_length());
  const reply = JSON.parse(output);
  assert.equal(reply.error, undefined);
  return reply;
}
function test({id, keys, context = 'prose', options = {}, expected}) {
  send({op:'focus', context});
  send({op:'options', ...options});
  let raw = '';
  for (const key of keys) {
    const state = send({op:'key', key});
    assert.equal(state.raw, raw += key, id);
    assert.equal(state.commit, null, id);
  }
  assert.equal(send({op:'commit'}).commit, expected, id);
}
const cases = JSON.parse(read('tests/cases.json'));
const samples = Array.from(html.matchAll(/data-keys="([^"]+)" data-text="([^"]+)"/g),
  ([, keys, expected]) => ({id:keys, keys, expected}));
assert.equal(cases.length, 68);
assert.equal(samples.length, 20);
for (const row of [...cases,...samples]) test(row);
send({op:'focus',context:'protected'});
assert.equal(send({op:'key',key:'x'}).raw, '');
console.log('Import-free browser module, ' + cases.length + ' cases and ' + samples.length + ' examples passed');
