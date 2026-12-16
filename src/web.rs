//! Página e servidor do ARA 119: preto com gradiente aquarela lateral,
//! anéis neon e a escala tipográfica como herói. Interação: sliders de
//! escala/espaçamento reorganizando um cartão ao vivo.

use crate::json;
use crate::nucleo::{demo, montar_sistema, sistema_json, PORTA, VERSAO};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn pagina_html() -> String {
    let s = demo();
    let degraus: String = s
        .tipografia
        .iter()
        .rev()
        .map(|d| {
            format!(
                "<div class=\"degrau\"><span class=\"amostra\" style=\"font-size:{}px\">Design</span>\
                 <span class=\"meta\">{} · {}px · {}rem</span></div>",
                d.px.min(52.0),
                d.nome,
                d.px,
                d.rem
            )
        })
        .collect();
    let tons: String = s
        .harmonias
        .tons
        .iter()
        .map(|t| format!("<span class=\"tom\" style=\"background:{t}\" title=\"{t}\"></span>"))
        .collect();
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 119 · Design Essencial</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;font-family:system-ui,sans-serif;color:#faf5ff;
background:#050505;min-height:100vh}}
.aquarela{{position:fixed;left:0;top:0;bottom:0;width:180px;pointer-events:none;
background:radial-gradient(240px 340px at 0 12%,#ec4899cc,transparent 70%),
radial-gradient(220px 320px at 0 48%,#f59e0bbb,transparent 70%),
radial-gradient(240px 340px at 0 86%,#38bdf8cc,transparent 70%);
filter:blur(28px);opacity:.85}}
main{{position:relative;max-width:1080px;margin:0 auto;padding:28px 20px 48px 84px}}
@media(max-width:700px){{main{{padding-left:44px}}}}
nav{{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:20px}}
nav span{{padding:7px 16px;border-radius:999px;border:1px solid #f0abfc55;
background:#ffffff0d;font-size:13px}}nav .ativo{{background:#ec4899;color:#fff;
box-shadow:0 0 18px #ec489988}}
h1{{font-size:42px;margin:0 0 6px}}h1 em{{font-style:normal;
background:linear-gradient(90deg,#f472b6,#fbbf24,#38bdf8);
-webkit-background-clip:text;background-clip:text;color:transparent}}
.sub{{color:#d8b4fe;max-width:620px;line-height:1.6}}
.grade{{display:grid;grid-template-columns:1.15fr .85fr;gap:18px;margin-top:22px}}
@media(max-width:860px){{.grade{{grid-template-columns:1fr}}}}
.vidro{{background:#ffffff0a;border:1px solid #ffffff1c;border-radius:26px;
padding:24px;backdrop-filter:blur(14px);box-shadow:0 18px 40px #0009}}
.vidro h2{{margin:0 0 14px;font-size:20px}}
.aneis{{display:flex;gap:14px;margin-bottom:8px}}
.anel{{width:54px;height:54px;border-radius:50%;border:5px solid #ec4899;
box-shadow:0 0 16px #ec489977,inset 0 0 12px #ec489955}}
.anel.b{{border-color:#f59e0b;box-shadow:0 0 16px #f59e0b77,inset 0 0 12px #f59e0b55}}
.anel.c{{border-color:#38bdf8;box-shadow:0 0 16px #38bdf877,inset 0 0 12px #38bdf855}}
.degrau{{display:flex;align-items:baseline;justify-content:space-between;gap:14px;
border-bottom:1px dashed #ffffff1a;padding:5px 0}}
.degrau .amostra{{font-weight:800;line-height:1.15}}
.degrau .meta{{color:#f0abfc;font-size:13px;white-space:nowrap}}
label{{display:block;margin:16px 0 4px;color:#e9d5ff;font-weight:600}}
input[type=range]{{width:100%;accent-color:#ec4899;height:30px}}
input[type=color]{{width:100%;height:52px;border:1px solid #ffffff33;border-radius:14px;
background:#ffffff10;padding:4px;cursor:pointer}}
#cartao{{margin-top:18px;border-radius:20px;background:#ffffff10;
border:1px solid #ffffff26;transition:padding .25s}}
#cartao h3{{margin:0;font-weight:800;line-height:1.15}}
#cartao p{{color:#e9d5ff;line-height:1.55}}
#cartao button{{border:none;border-radius:999px;padding:12px 26px;font-weight:800;
color:#fff;cursor:pointer;background:linear-gradient(90deg,#ec4899,#f59e0b);
box-shadow:0 0 18px #ec489977}}
.tons{{display:flex;gap:8px;margin-top:10px}}
.tom{{flex:1;height:46px;border-radius:12px}}
#harmonias{{color:#e9d5ff;line-height:1.7;font-size:14px;margin-top:12px}}
footer{{color:#a78bca;font-size:13px;margin-top:26px;line-height:1.6}}
</style></head><body><div class="aquarela"></div><main>
<nav><span class="ativo">Tipografia</span><span>Cor</span><span>Espaçamento</span>
<span>Regra 60-30-10</span></nav>
<h1>Design <em>Essencial</em></h1>
<p class="sub">Cor, tipografia e espaçamento para não-designers. Quatro decisões
— base, razão, unidade de espaço e cor — viram um mini-sistema coerente.
Mexa nos sliders e veja o cartão se reorganizar.</p>
<div class="grade">
<section class="vidro"><div class="aneis"><span class="anel"></span>
<span class="anel b"></span><span class="anel c"></span></div>
<h2>Escala tipográfica (herói)</h2><div id="escala">{degraus}</div>
<div class="tons" id="tons">{tons}</div>
<p id="harmonias"></p></section>
<section class="vidro"><h2>Monte o seu sistema</h2>
<label>Fonte base: <span id="base-v">16</span>px</label>
<input type="range" id="base" min="12" max="20" step="1" value="16">
<label>Razão da escala: <span id="razao-v">1.25</span></label>
<input type="range" id="razao" min="1.1" max="1.6" step="0.01" value="1.25">
<label>Unidade de espaçamento: <span id="esp-v">8</span>px</label>
<input type="range" id="esp" min="4" max="8" step="4" value="8">
<label>Cor principal</label>
<input type="color" id="cor" value="#7c3aed">
<div id="cartao"><h3 id="cartao-titulo">Um cartão bem composto</h3>
<p id="cartao-texto">Título, texto e botão seguindo a mesma escala e a mesma
régua de espaçamento. Nada de tamanhos inventados na hora.</p>
<button id="cartao-botao">Começar</button></div>
</section></div>
<footer>Roda só em 127.0.0.1:1190, sem rede externa. As contas são refeitas
pela API local a cada ajuste — nada sai desta máquina.</footer>
</main><script>
const $=id=>document.getElementById(id);
let timer=null;
async function atualizar(){{
  const corpo={{base_px:+$('base').value,razao:+$('razao').value,
    unidade_espaco:+$('esp').value,cor:$('cor').value}};
  $('base-v').textContent=corpo.base_px;
  $('razao-v').textContent=corpo.razao.toFixed(2);
  $('esp-v').textContent=corpo.unidade_espaco;
  const r=await fetch('/api/escala',{{method:'POST',
    headers:{{'content-type':'application/json'}},body:JSON.stringify(corpo)}});
  const d=await r.json(); if(!d.ok) return;
  const s=d.sistema;
  $('escala').innerHTML=[...s.tipografia].reverse().map(g=>
    '<div class="degrau"><span class="amostra" style="font-size:'+
    Math.min(g.px,52)+'px">Design</span><span class="meta">'+g.nome+' · '+
    g.px+'px · '+g.rem+'rem</span></div>').join('');
  $('tons').innerHTML=s.harmonias.tons.map(t=>
    '<span class="tom" style="background:'+t+'" title="'+t+'"></span>').join('');
  $('harmonias').textContent='Complementar '+s.harmonias.complementar+
    ' · análogas '+s.harmonias.analogas.join(' e ')+' · tríade '+
    s.harmonias.triade.join(' e ')+'. Contraste: '+s.contraste_no_branco+
    ':1 no branco, '+s.contraste_no_preto+':1 no preto. '+s.dicas[0];
  const titulo=s.tipografia.find(g=>g.nome==='título');
  const corpoG=s.tipografia.find(g=>g.nome==='corpo');
  const cartao=$('cartao');
  cartao.style.padding=(s.unidade_espaco*3)+'px';
  $('cartao-titulo').style.fontSize=titulo.px+'px';
  $('cartao-texto').style.fontSize=corpoG.px+'px';
  $('cartao-texto').style.margin=(s.unidade_espaco*2)+'px 0';
  $('cartao-botao').style.background=s.harmonias.base;
}}
['base','razao','esp','cor'].forEach(id=>$(id).addEventListener('input',()=>{{
  clearTimeout(timer); timer=setTimeout(atualizar,120);
}}));
atualizar();
</script></body></html>"##
    )
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let cabecalho = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {tipo}\r\ncontent-length: {}\r\n\
         cache-control: no-store\r\nconnection: close\r\n\r\n",
        corpo.len()
    );
    let _ = stream.write_all(cabecalho.as_bytes());
    let _ = stream.write_all(corpo.as_bytes());
}

fn tratar(mut stream: TcpStream) {
    let mut buffer = [0u8; 16384];
    let lidos = stream.read(&mut buffer).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buffer[..lidos]).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina_html()),
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara119\",\"nome\":\"Design Essencial\",\
                 \"versao\":\"{VERSAO}\",\"porta\":{PORTA}}}"
            ),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"sistema\":{}}}", sistema_json(&demo())),
        ),
        ("POST", "/api/escala") => {
            let resultado = montar_sistema(
                json::numero(corpo, "base_px").unwrap_or(16.0),
                json::numero(corpo, "razao").unwrap_or(1.25),
                json::numero(corpo, "unidade_espaco").unwrap_or(8.0),
                &json::texto(corpo, "cor").unwrap_or_else(|| "#7C3AED".to_string()),
            );
            match resultado {
                Ok(sistema) => responder(
                    &mut stream,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &format!("{{\"ok\":true,\"sistema\":{}}}", sistema_json(&sistema)),
                ),
                Err(erro) => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"ok\":false,\"erro\":\"{}\"}}", json::escapar(&erro)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":false,\"erro\":\"rota não encontrada: {}\"}}",
                json::escapar(caminho)
            ),
        ),
    }
}

/// Sobe o servidor em thread e devolve a porta real (útil em testes
/// com porta 0). Escuta só em 127.0.0.1.
pub fn iniciar(porta: u16) -> Result<u16, String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    let porta_real = ouvinte.local_addr().map(|a| a.port()).unwrap_or(porta);
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming() {
            if let Ok(stream) = conexao {
                std::thread::spawn(move || tratar(stream));
            }
        }
    });
    Ok(porta_real)
}

pub fn servir(porta: u16) -> Result<(), String> {
    iniciar(porta)?;
    println!("ARA 119 · Design Essencial em http://127.0.0.1:{porta}/");
    println!("Só nesta máquina. Ctrl+C para fechar.");
    loop {
        std::thread::park();
    }
}
