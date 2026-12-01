const fs=require('fs');
const rows=fs.readFileSync('rows.tsv','utf8').trim().split('\n').map(l=>l.split('\t')).filter(r=>r.length==7)
 .map(r=>({label:r[0],repo:r[1],path:r[2],bytes:+r[3],lines:+r[4],bullets:+r[5],headings:+r[6]}));
const names={claude:'CLAUDE.md',agents:'AGENTS.md',gemini:'GEMINI.md',cursorrules:'.cursorrules',copilot:'copilot-instructions.md'};
const q=(a,p)=>{const s=[...a].sort((x,y)=>x-y);if(!s.length)return 0;const i=(s.length-1)*p,lo=Math.floor(i),hi=Math.ceil(i);return s[lo]+(s[hi]-s[lo])*(i-lo)};
function stats(rs){const b=rs.map(r=>r.bytes);const sh=t=>+(100*b.filter(x=>x>t).length/b.length).toFixed(1);
 const med=q(b,.5);return {n:rs.length,median_bytes:Math.round(med),p75:Math.round(q(b,.75)),p90:Math.round(q(b,.9)),p99:Math.round(q(b,.99)),max:Math.max(...b),
 median_bullets:q(rs.map(r=>r.bullets),.5),median_lines:q(rs.map(r=>r.lines),.5),median_headings:q(rs.map(r=>r.headings),.5),
 median_tokens:Math.round(med/4),tokens_per_200_prompts:Math.round(med/4*200),
 pct_over_2KB:sh(2048),pct_over_5KB:sh(5120),pct_over_10KB:sh(10240),pct_over_20KB:sh(20480)}}
// dedupe repo+path
const seen=new Set();const uniq=rows.filter(r=>{const k=r.repo+'\0'+r.path;if(seen.has(k))return false;seen.add(k);return true});
const out={generated:new Date().toISOString(),per_filename:{},overall:stats(uniq),distinct_repos:new Set(uniq.map(r=>r.repo)).size};
for(const k in names){const rs=uniq.filter(r=>r.label==k);if(rs.length)out.per_filename[names[k]]=stats(rs)}
fs.writeFileSync('summary.json',JSON.stringify(out,null,1));
fs.writeFileSync('census.tsv','repo\tpath\tbytes\tlines\tbullets\theadings\n'+uniq.map(r=>[r.repo,r.path,r.bytes,r.lines,r.bullets,r.headings].join('\t')).join('\n')+'\n');
const cols=['n','median_bytes','p75','p90','p99','max','median_bullets','median_tokens','pct_over_2KB','pct_over_5KB','pct_over_10KB','pct_over_20KB','tokens_per_200_prompts'];
let md='| file | '+cols.join(' | ')+' |\n|'+'---|'.repeat(cols.length+1)+'\n';
for(const [k,v] of [...Object.entries(out.per_filename),['ALL',out.overall]])md+=`| ${k} | ${cols.map(c=>v[c]).join(' | ')} |\n`;
fs.writeFileSync('table.md',md);console.log(md);console.log('distinct repos',out.distinct_repos)
