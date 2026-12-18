//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan_texture, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19830;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Texture and Mouthfeel Lab · ara1983</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f472b633,transparent),#130b12;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#f472b6}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f472b6;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero svg{max-width:100%;height:auto}.hero p{color:#f472b6;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
input[type=checkbox]{width:26px;height:26px;accent-color:#f472b6}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#f472b6;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#f472b6;border:1.5px solid #f472b6;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#f472b614;border:1px solid #f472b655;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:24px;color:#f472b6;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:minmax(280px,5fr) 7fr;gap:18px;align-items:start}@media(max-width:760px){.wrap{grid-template-columns:1fr}}.hero{text-align:center}.form{grid-template-columns:repeat(auto-fit,minmax(150px,1fr))!important}
</style></head><body>
<header><div><h1><span class="num">ara1983</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="420" height="200" role="img" aria-label="hero"><path d="M40 12 h240 v26 q-60 12-120 0 q-60-12-120 0 z" fill="#f472b6" opacity="0.82"/><path d="M40 46 h240 v38 q-60 12-120 0 q-60-12-120 0 z" fill="#fb923c" opacity="0.82"/><path d="M40 92 h240 v18 q-60 12-120 0 q-60-12-120 0 z" fill="#facc15" opacity="0.82"/><path d="M40 118 h240 v32 q-60 12-120 0 q-60-12-120 0 z" fill="#4ade80" opacity="0.82"/><path d="M40 158 h240 v22 q-60 12-120 0 q-60-12-120 0 z" fill="#38bdf8" opacity="0.82"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Texture and Mouthfeel Lab", "subtitle": "Crisp, creamy, chewy texture design lab", "hero": "The stack, layer by layer", "run": "Design the bite", "demo": "Load demo", "result": "Texture report", "note": "Design heuristic — prototype a bite and taste.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "v_yes": "Yes", "v_no": "No", "f_crisp": "Crisp (0-10)", "f_creamy": "Creamy (0-10)", "f_chewy": "Chewy (0-10)", "f_juicy": "Juicy (0-10)", "f_tender": "Tender (0-10)", "f_warm_cold_contrast": "Warm/cold contrast", "opt_crisp": "Crisp", "opt_creamy": "Creamy", "opt_chewy": "Chewy", "opt_juicy": "Juicy", "opt_tender": "Tender", "r_contrast_score": "Contrast score", "r_balance": "Balance", "r_total": "Total", "r_dominant": "Dominant", "r_missing": "Missing", "r_layer_order": "Layer order (top→base)", "r_suggestions": "Fixes", "r_warnings": "Warnings", "v_flat": "Flat", "v_gentle": "Gentle", "v_lively": "Lively", "v_dramatic": "Dramatic", "s_add_crisp_top": "Add a crisp top added at the last second.", "s_add_cream_base": "Anchor it with a creamy base (purée, sauce, yogurt).", "s_add_juice": "Add juice: a salsa, citrus segments or a spoon of broth.", "s_warm_cold": "Try warm/cold contrast: hot base, cold garnish (or reverse).", "w_soggy_risk": "High juice over high crisp: it will go soggy fast — serve apart.", "w_monotonous": "All textures are close together: the bite reads monotonous.", "w_heavy_chew": "Very chewy: portion small or pair with something juicy."}, "pt": {"title": "Texture and Mouthfeel Lab", "subtitle": "Laboratório de textura crocante, cremosa e mastigável", "hero": "A pilha, camada a camada", "run": "Desenhar a mordida", "demo": "Carregar demo", "result": "Relatório de textura", "note": "Heurística de design — monte uma mordida e prove.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "v_yes": "Sim", "v_no": "Não", "f_crisp": "Crocante (0-10)", "f_creamy": "Cremoso (0-10)", "f_chewy": "Mastigável (0-10)", "f_juicy": "Suculento (0-10)", "f_tender": "Macio (0-10)", "f_warm_cold_contrast": "Contraste quente/frio", "opt_crisp": "Crocante", "opt_creamy": "Cremoso", "opt_chewy": "Mastigável", "opt_juicy": "Suculento", "opt_tender": "Macio", "r_contrast_score": "Pontuação de contraste", "r_balance": "Equilíbrio", "r_total": "Total", "r_dominant": "Dominante", "r_missing": "Faltando", "r_layer_order": "Ordem das camadas (topo→base)", "r_suggestions": "Correções", "r_warnings": "Alertas", "v_flat": "Sem graça", "v_gentle": "Suave", "v_lively": "Vivo", "v_dramatic": "Dramático", "s_add_crisp_top": "Adicione um topo crocante no último segundo.", "s_add_cream_base": "Ancore com uma base cremosa (purê, molho, iogurte).", "s_add_juice": "Adicione suculência: salsa, gomos cítricos ou uma colher de caldo.", "s_warm_cold": "Experimente contraste quente/frio: base quente, guarnição fria (ou o inverso).", "w_soggy_risk": "Muita suculência sobre muito crocante: encharca rápido — sirva separado.", "w_monotonous": "Todas as texturas estão próximas: a mordida fica monótona.", "w_heavy_chew": "Muito mastigável: porção pequena ou combine com algo suculento."}, "es": {"title": "Texture and Mouthfeel Lab", "subtitle": "Laboratorio de textura crujiente, cremosa y masticable", "hero": "La pila, capa a capa", "run": "Diseñar el bocado", "demo": "Cargar demo", "result": "Informe de textura", "note": "Heurística de diseño — monta un bocado y prueba.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "v_yes": "Sí", "v_no": "No", "f_crisp": "Crujiente (0-10)", "f_creamy": "Cremoso (0-10)", "f_chewy": "Masticable (0-10)", "f_juicy": "Jugoso (0-10)", "f_tender": "Tierno (0-10)", "f_warm_cold_contrast": "Contraste caliente/frío", "opt_crisp": "Crujiente", "opt_creamy": "Cremoso", "opt_chewy": "Masticable", "opt_juicy": "Jugoso", "opt_tender": "Tierno", "r_contrast_score": "Puntuación de contraste", "r_balance": "Equilibrio", "r_total": "Total", "r_dominant": "Dominante", "r_missing": "Faltante", "r_layer_order": "Orden de capas (arriba→base)", "r_suggestions": "Correcciones", "r_warnings": "Avisos", "v_flat": "Plano", "v_gentle": "Suave", "v_lively": "Vivo", "v_dramatic": "Dramático", "s_add_crisp_top": "Añade un toque crujiente en el último segundo.", "s_add_cream_base": "Ánclalo con una base cremosa (puré, salsa, yogur).", "s_add_juice": "Añade jugo: salsa, gajos cítricos o una cucharada de caldo.", "s_warm_cold": "Prueba contraste caliente/frío: base caliente, guarnición fría (o al revés).", "w_soggy_risk": "Mucho jugo sobre mucho crujiente: se empapa rápido — sirve aparte.", "w_monotonous": "Todas las texturas están cerca: el bocado suena monótono.", "w_heavy_chew": "Muy masticable: porción pequeña o combínalo con algo jugoso."}};
var FIELDS=[{"id": "crisp", "type": "number", "options": null, "default": 8}, {"id": "creamy", "type": "number", "options": null, "default": 6}, {"id": "chewy", "type": "number", "options": null, "default": 3}, {"id": "juicy", "type": "number", "options": null, "default": 7}, {"id": "tender", "type": "number", "options": null, "default": 5}, {"id": "warm_cold_contrast", "type": "checkbox", "options": null, "default": true}];
var lang=localStorage.getItem("ara1983-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type=fd.type==="checkbox"?"checkbox":"number";inp.step="any";}
    inp.id="in-"+fd.id;
    if(fd.type==="checkbox")inp.checked=!!fd.default;else inp.value=fd.default;
    lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);
    if(el)vals[fd.id]=fd.type==="checkbox"?el.checked:el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined){
    var el=document.getElementById("in-"+fd.id);
    if(fd.type==="checkbox")el.checked=vals[fd.id];else el.value=vals[fd.id];}});
}
function trCode(x){
  var prefs=["w_","s_","v_","opt_","f_"];
  for(var i=0;i<prefs.length;i++){var k=prefs[i]+x;if(t(k)!==k)return t(k);}
  return String(x).replace(/_/g," ");
}
function fmt(v){
  if(Array.isArray(v))return v.map(trCode).join(" · ");
  if(typeof v==="boolean")return v?t("v_yes"):t("v_no");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  if(typeof v==="string")return trCode(v);
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  if(data.error){var e=document.createElement("div");e.className="warn";e.textContent=data.error;out.appendChild(e);return;}
  Object.keys(data).forEach(function(k){
    if((k==="warnings"||k==="suggestions")&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"||k==="suggestions"){d.className="warn";
      d.textContent=(t("r_"+k)!=="r_"+k?t("r_"+k):k)+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!=="r_"+k?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);
    p[fd.id]=fd.type==="select"?el.value:(fd.type==="checkbox"?el.checked:Number(el.value));});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/texture",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1983-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, content_type: &str, body: &str) {
    let status = match code {
        200 => "200 OK",
        400 => "400 Bad Request",
        404 => "404 Not Found",
        _ => "500 Internal Server Error",
    };
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status, content_type, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1983 http://127.0.0.1:{}", actual);
    for stream in listener.incoming() {
        if let Ok(mut stream) = stream {
            handle(&mut stream, actual);
        }
    }
    Ok(())
}

fn handle(stream: &mut std::net::TcpStream, port: u16) {
    let mut buf = [0u8; 16384];
    let read = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..read]).to_string();
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\": true, \"agente\": \"ara1983\", \"porta\": {}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan_texture(&demo_input()).unwrap();
            respond(stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/texture") => match parse_input(body).and_then(|i| plan_texture(&i)) {
            Ok(r) => respond(stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\": \"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(stream, 404, "application/json; charset=utf-8", "{\"error\": \"not found\"}"),
    }
}
