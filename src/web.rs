//! Trilingual page for ARA 1363 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1363 — Regional Cuisine Explorer</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#5c4303,transparent),radial-gradient(820px 520px at 112% 112%,#3a2403,transparent),#171106;color:#fff8e6}
.wrap{max-width:1180px;margin:auto;padding:22px 18px 40px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fff8e6;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f5c542,#e8871e);color:#160f02}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px;line-height:1.05}.sub{color:#e8d5a8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 44px rgba(0,0,0,.35)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:22px;padding:16px;backdrop-filter:blur(12px);min-width:0}
.stat small{display:block;color:#f5c542;font-weight:800;letter-spacing:.06em;text-transform:uppercase;font-size:12px}
.stat b{font-size:clamp(26px,4vw,40px);display:block;margin-top:6px;overflow-wrap:anywhere}
textarea,input,select{width:100%;border-radius:16px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#fff8e6;padding:13px;font:inherit}
textarea{min-height:128px;font-family:ui-monospace,monospace;font-size:14px}
label{display:block;font-weight:700;margin:12px 0 6px;color:#e8d5a8}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#f5c542,#e8871e);color:#160f02;cursor:pointer;margin-top:14px}
.note{color:#e8d5a8;font-size:14px;line-height:1.55;margin-top:16px}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);overflow:hidden;margin-top:8px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#f5c542,#e8871e)}
.chip{display:inline-block;padding:5px 12px;border-radius:999px;background:rgba(255,255,255,.1);border:1px solid #f5c54266;margin:3px 4px 3px 0;font-size:13px;font-weight:650}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px}
a{color:#f5c542}
@media(max-width:640px){.card{padding:16px}h1{font-size:32px}}

.map{position:relative;min-height:340px;border-radius:22px;background:radial-gradient(circle at 30% 35%,rgba(245,197,66,.16),transparent 55%),radial-gradient(rgba(255,255,255,.14) 1.5px,transparent 1.6px);background-size:auto,26px 26px;overflow:hidden}
.node{position:absolute;transform:translate(-50%,-50%);text-align:center;max-width:150px}
.node i{display:block;width:54px;height:54px;margin:auto;border-radius:50%;background:radial-gradient(circle at 35% 30%,#ffe9a8,#f5c542 60%,#e8871e);box-shadow:0 0 26px #f5c54288;color:#3a2403;font-style:normal;font-weight:900;line-height:54px}
.node span{display:block;margin-top:6px;font-weight:750;font-size:13px;text-shadow:0 2px 8px #000}
.node small{color:var(--x,#e8d5a8);font-size:12px}
.dish{border-left:4px solid #f5c542}
.grid2{display:grid;grid-template-columns:1.25fr .9fr;gap:18px}
@media(max-width:860px){.grid2{grid-template-columns:1fr}}

</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1363</strong><span style="padding:8px 4px" data-i18n="local"></span></div>
<nav class="pill" aria-label="language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>

<div class="stats" id="stats"></div>
<div class="grid2">
<section class="card"><h2 data-i18n="map"></h2><div class="map" id="map"></div>
<h3 data-i18n="connections"></h3><div id="links"></div></section>
<section class="card"><h2 data-i18n="matches"></h2><div id="rows"></div>
<p class="note" id="unknown"></p></section>
</div>
<section class="card"><h2 data-i18n="tryit"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>

<p class="note" data-i18n="limits"></p></div>
<script id="i18n-data" type="application/json">{"en":{"local":"local · private","title":"Regional Cuisine Explorer","subtitle":"A corn-yellow ingredient map: your pantry lights up emblematic regional dishes, the connections between them and the curiosity behind each one — private and offline.","map":"Ingredient map","matches":"Closest dishes","connections":"Connections between dishes","tryit":"Explore your pantry","tryhint":"Paste JSON like the example ({\"ingredients\":[\"cassava\",\"shrimp\",\"rice\"]}); Portuguese aliases work too.","run":"Explore","score":"match","shared":"shares","unknown":"Not in the catalog yet","stat_matches":"Dishes found","stat_links":"Connections","stat_top":"Closest dish","limits":"Honest limits: a small curated catalog (8 dishes), not an encyclopedia or a recipe book. Curiosities are short cultural notes; check real recipes for allergies and food safety.","ok":"Map updated.","err":"Invalid JSON or empty ingredient list."},"pt":{"local":"local · privado","title":"Explorador de Culinária Regional","subtitle":"Um mapa de ingredientes amarelo-milho: sua despensa acende pratos regionais emblemáticos, as conexões entre eles e a curiosidade de cada um — privado e offline.","map":"Mapa de ingredientes","matches":"Pratos mais próximos","connections":"Conexões entre pratos","tryit":"Explore sua despensa","tryhint":"Cole JSON como o exemplo ({\"ingredients\":[\"mandioca\",\"camarão\",\"arroz\"]}); apelidos em português funcionam.","run":"Explorar","score":"encontro","shared":"compartilha","unknown":"Ainda fora do catálogo","stat_matches":"Pratos encontrados","stat_links":"Conexões","stat_top":"Prato mais próximo","limits":"Limites honestos: catálogo pequeno e curado (8 pratos), não é enciclopédia nem livro de receitas. Curiosidades são notas culturais curtas; confira receitas reais para alergias e segurança alimentar.","ok":"Mapa atualizado.","err":"JSON inválido ou lista de ingredientes vazia."},"es":{"local":"local · privado","title":"Explorador de Cocina Regional","subtitle":"Un mapa de ingredientes amarillo maíz: tu despensa ilumina platos regionales emblemáticos, las conexiones entre ellos y la curiosidad de cada uno — privado y sin conexión.","map":"Mapa de ingredientes","matches":"Platos más cercanos","connections":"Conexiones entre platos","tryit":"Explora tu despensa","tryhint":"Pega JSON como el ejemplo ({\"ingredients\":[\"cassava\",\"shrimp\",\"rice\"]}); también acepta alias en portugués.","run":"Explorar","score":"encuentro","shared":"comparte","unknown":"Aún fuera del catálogo","stat_matches":"Platos encontrados","stat_links":"Conexiones","stat_top":"Plato más cercano","limits":"Límites honestos: catálogo pequeño y curado (8 platos), no es una enciclopedia ni un recetario. Las curiosidades son notas culturales breves; verifica recetas reales para alergias y seguridad alimentaria.","ok":"Mapa actualizado.","err":"JSON no válido o lista de ingredientes vacía."}}</script>
<script>
const I18N=JSON.parse(document.getElementById("i18n-data").textContent);
let lang=localStorage.getItem("ara1363-lang") || "en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s==null?"":s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));}

function render(d,t){
 const pos=[[22,30],[52,18],[80,34],[34,62],[66,58],[88,74],[16,84],[50,86]];
 document.getElementById("stats").innerHTML=
  '<div class="stat"><small>'+t.stat_matches+'</small><b>'+d.count+'</b></div>'+
  '<div class="stat"><small>'+t.stat_links+'</small><b>'+d.connections.length+'</b></div>'+
  '<div class="stat"><small>'+t.stat_top+'</small><b>'+esc(d.top||"—")+'</b></div>';
 document.getElementById("map").innerHTML=d.matches.map((x,i)=>
  '<div class="node" style="left:'+pos[i%8][0]+'%;top:'+pos[i%8][1]+'%"><i>'+Math.round(x.score)+'</i><span>'+esc(x.dish)+'</span><small>'+esc(x.region)+'</small></div>').join("");
 document.getElementById("rows").innerHTML=d.matches.map(x=>
  '<div class="row dish"><div><strong>'+esc(x.dish)+'</strong> · '+esc(x.region)+'<div>'+x.matched.map(m=>'<span class="chip">'+esc(m)+'</span>').join("")+'</div><p class="note">'+esc(x.curiosity[lang])+'</p></div><span>'+t.score+' <b>'+x.score.toFixed(1)+'</b></span><div class="bar" style="flex-basis:100%"><i style="width:'+x.score+'%"></i></div></div>').join("");
 document.getElementById("links").innerHTML=d.connections.map(c=>
  '<div class="row"><span><strong>'+esc(c.a)+'</strong> ↔ <strong>'+esc(c.b)+'</strong></span><span>'+t.shared+' '+c.shared.map(esc).join(", ")+'</span></div>').join("");
 document.getElementById("unknown").textContent=d.unknown.length?t.unknown+": "+d.unknown.join(", "):"";
}

function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||e.dataset.i18n);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render(data,I18N[lang]);}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1363-lang",lang);apply();});

document.getElementById("input").value=JSON.stringify({ingredients:["cassava","shrimp","rice"]},null,2);
function payload(){return JSON.parse(document.getElementById("input").value);}

document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/explore",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())});
 if(!r.ok)throw 0; data=await r.json(); render(data,I18N[lang]); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"#;
