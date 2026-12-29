import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
const src=readFileSync(new URL('../reference/TechIME-Live.html',import.meta.url),'utf8');
// Run only the conversion portion of the bundled, unmodified prototype.
assert.equal(createHash('sha256').update(src).digest('hex'),'70200a98939b313f6689b23e359c7b0a478840b42b795f84fff3c65457e333c1');
const script=src.split('<script>')[1].split('const $=id=>')[0];
const {convert,tech}=runInNewContext(script+'\n;({convert,tech})',{}, {timeout:3000});
const cases=JSON.parse(readFileSync(new URL('cases.json',import.meta.url),'utf8'));
const canonical=tech.map(([v])=>v).filter(v=>convert(v).text===v);
console.log('登録表記の維持',canonical.length,'/',tech.length);
let ok=0, count=0;
for(const c of cases){
 if(c.context!=='prose')continue;
 count++;
 let text='';
 for(let i=1;i<=c.keys.length;i++)text=convert(c.keys.slice(0,i),c.options).text;
 if(text===c.expected)ok++;
 else console.log(c.id,JSON.stringify(text),'→ 期待値',JSON.stringify(c.expected));
}
console.log('試作の最終出力が一致',ok,'/',count,'（文章モードの合成例のみ）');
console.log('比較用の計測です。製品の合否判定やOS統合テストには使えません。');
