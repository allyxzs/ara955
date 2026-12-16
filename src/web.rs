//! Servidor local (só 127.0.0.1, só stdlib) e página das sinapses.
use crate::grafico::grafico_svg;
use crate::jsonmini::config_de_json;
use crate::rede::{demo, resultado_json, simular, Config};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA_HTML: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 955 — Chips Neuromórficos</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#03060f;color:#d7e7ff;
font-family:ui-monospace,Menlo,monospace}
main{max-width:1080px;margin:0 auto;padding:26px 22px 36px}
h1{margin:0 0 4px;font-size:30px;color:#fff3cf}
.sub{color:#93a9c9;margin:0 0 14px}
.selo{display:inline-block;border:1.5px dashed #ffd76a;color:#ffe9a8;
padding:4px 10px;border-radius:999px;font-size:12px;margin-bottom:16px}
#ceu{width:100%;height:440px;display:block;background:radial-gradient(circle at 50% 42%,#0a1730,#03060f 72%);
border:1.5px solid #1d3358;border-radius:16px}
.painel{display:flex;flex-wrap:wrap;gap:16px;align-items:end;margin-top:16px;
background:#071224;border:1.5px solid #1d3358;border-radius:12px;padding:14px 16px}
label{font-size:12px;color:#93a9c9;display:block;margin-bottom:4px}
input{background:#03060f;color:#ffe9a8;border:1.5px solid #3a5a8c;border-radius:6px;
padding:7px 9px;font:inherit;width:120px}
button{background:#ffd76a;color:#231a02;border:0;border-radius:999px;
padding:10px 20px;font:inherit;font-weight:700;cursor:pointer}
#stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));
gap:12px;margin-top:16px}
.stat{background:#071224;border:1.5px solid #1d3358;border-radius:12px;padding:12px 14px}
.stat b{display:block;font-size:24px;color:#ffd76a}
.stat span{font-size:12px;color:#93a9c9}
footer{margin-top:18px;font-size:12px;color:#5b7194}
</style></head><body><main>
<p style="margin:0;color:#5b7194;font-size:12px;letter-spacing:.16em">ARA-955 · 127.0.0.1:9550</p>
<h1>Chips Neuromórficos</h1>
<p class="sub">Processadores que imitam o cérebro: só gastam energia quando um neurônio dispara.</p>
<span class="selo">SIMULAÇÃO ROTULADA — rede spiking de brinquedo, energia por spike inventada</span>
<canvas id="ceu" width="1040" height="440" aria-label="Rede de sinapses luminosas com pulsos viajando"></canvas>
<form class="painel" id="form">
<div><label for="neuronios">Neurônios</label><input id="neuronios" type="number" value="64" min="2" max="512"></div>
<div><label for="taxa">Taxa de entrada</label><input id="taxa" type="number" value="0.10" step="0.01" min="0" max="1"></div>
<div><label for="limiar">Limiar</label><input id="limiar" type="number" value="1" step="0.1" min="0.1"></div>
<div><label for="passos">Passos (ms)</label><input id="passos" type="number" value="200" min="10" max="5000"></div>
<button type="submit">Disparar spikes</button>
</form>
<section id="stats"></section>
<footer>Local e privado: roda só em 127.0.0.1:9550, sem rede externa. Um chip neuromórfico real troca o relógio global por eventos: silêncio custa quase nada.</footer>
</main>
<script>
const cv=document.getElementById('ceu'),ctx=cv.getContext('2d');
let nos=[],arestas=[],pulsos=[],intensidade=0.4;
function montar(n){
 let s=955;const rnd=()=>{s=(s*1103515245+12345)%2147483648;return s/2147483648};
 nos=Array.from({length:Math.min(n,90)},()=>({x:50+rnd()*940,y:36+rnd()*368,r:2.6+rnd()*3.4,f:rnd()*6.28}));
 arestas=[];
 nos.forEach((a,i)=>{const perto=nos.map((b,j)=>[Math.hypot(a.x-b.x,a.y-b.y),j])
  .filter(([d,j])=>j!==i).sort((p,q)=>p[0]-q[0]).slice(0,2);
  perto.forEach(([,j])=>arestas.push([i,j]))});
}
function desenhar(t){
 ctx.clearRect(0,0,1040,440);
 ctx.strokeStyle='rgba(88,140,220,.28)';ctx.lineWidth=1;
 arestas.forEach(([i,j])=>{ctx.beginPath();ctx.moveTo(nos[i].x,nos[i].y);
  ctx.lineTo(nos[j].x,nos[j].y);ctx.stroke()});
 if(Math.random()<intensidade&&arestas.length){
  const [i,j]=arestas[Math.floor(Math.random()*arestas.length)];
  pulsos.push({i,j,p:0});}
 pulsos=pulsos.filter(p=>p.p<1);
 pulsos.forEach(p=>{p.p+=0.022;const a=nos[p.i],b=nos[p.j];
  const x=a.x+(b.x-a.x)*p.p,y=a.y+(b.y-a.y)*p.p;
  const g=ctx.createRadialGradient(x,y,0,x,y,13);
  g.addColorStop(0,'rgba(255,230,150,.95)');g.addColorStop(1,'rgba(255,200,60,0)');
  ctx.fillStyle=g;ctx.beginPath();ctx.arc(x,y,13,0,6.29);ctx.fill()});
 nos.forEach(a=>{const brilho=.65+.35*Math.sin(t/420+a.f);
  ctx.fillStyle=`rgba(255,215,106,${brilho})`;
  ctx.beginPath();ctx.arc(a.x,a.y,a.r,0,6.29);ctx.fill()});
 requestAnimationFrame(desenhar);
}
async function simular(ev){
 if(ev)ev.preventDefault();
 const corpo={neuronios:+document.getElementById('neuronios').value,
  taxa_entrada:+document.getElementById('taxa').value,
  limiar:+document.getElementById('limiar').value,
  passos:+document.getElementById('passos').value};
 const r=await fetch('/api/simular',{method:'POST',
  headers:{'Content-Type':'application/json'},body:JSON.stringify(corpo)});
 const d=await r.json();
 if(d.erro){document.getElementById('stats').innerHTML=
  `<div class="stat"><b>erro</b><span>${d.erro}</span></div>`;return}
 montar(d.neuronios);
 intensidade=Math.min(1,d.spikes_total/Math.max(1,d.neuronios*d.passos)*14);
 document.getElementById('stats').innerHTML=[
  [d.spikes_total,'spikes disparados'],[d.neuronios_ativos+'/'+d.neuronios,'neurônios ativos'],
  [d.taxa_media_hz+' Hz','taxa média por neurônio'],
  [d.energia_spiking_nj+' nJ','energia spiking (simulada)'],
  [d.energia_denso_nj+' nJ','energia densa comparada'],
  [d.economia_pct+'%','economia simulada']]
  .map(([v,l])=>`<div class="stat"><b>${v}</b><span>${l}</span></div>`).join('');
}
document.getElementById('form').addEventListener('submit',simular);
montar(64);requestAnimationFrame(desenhar);simular();
</script></body></html>
"#;

/// Resposta pura (testável sem socket): (status, tipo, corpo).
pub fn responder(metodo: &str, rota: &str, corpo: &str) -> (u16, &'static str, String) {
    let rota = rota.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA_HTML.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!(
                "{{\"ok\":true,\"agente\":\"ara955\",\"porta\":{},\"nome\":\"Chips Neuromórficos\",\"simulacao_rotulada\":true}}",
                crate::PORTA_PADRAO
            ),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            resultado_json(&Config::default(), &demo()),
        ),
        ("GET", "/grafico.svg") => (200, "image/svg+xml", grafico_svg()),
        ("POST", "/api/simular") => match config_de_json(corpo) {
            Ok(cfg) => match simular(&cfg) {
                Ok(r) => (200, "application/json; charset=utf-8", resultado_json(&cfg, &r)),
                Err(e) => (400, "application/json; charset=utf-8", format!("{{\"erro\":\"{e}\"}}")),
            },
            Err(e) => (400, "application/json; charset=utf-8", format!("{{\"erro\":\"{e}\"}}")),
        },
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota desconhecida\"}".to_string(),
        ),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 955 — Chips Neuromórficos em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut fluxo) = fluxo {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let lidos = fluxo.read(&mut buf).unwrap_or(0);
                let texto = String::from_utf8_lossy(&buf[..lidos]).to_string();
                let mut partes = texto.splitn(2, "\r\n\r\n");
                let cabecalho = partes.next().unwrap_or("");
                let corpo = partes.next().unwrap_or("");
                let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
                let metodo = linha.next().unwrap_or("GET");
                let rota = linha.next().unwrap_or("/");
                let (status, tipo, resposta) = responder(metodo, rota, corpo);
                let razao = if status == 200 { "OK" } else { "Erro" };
                let saida = format!(
                    "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}",
                    resposta.len()
                );
                let _ = fluxo.write_all(saida.as_bytes());
            });
        }
    }
    Ok(())
}
