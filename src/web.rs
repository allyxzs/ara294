//! Servidor local (127.0.0.1:2940) e página azul vidro — só std.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json::analisar_json;
use crate::nucleo::{analisar, analise_json, demo, entrada_de_json};

pub const PORTA: u16 = 2940;

pub const PAGINA: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 294 · Tradução Comunitária</title>
<style>
:root{--bg:#071423;--card:rgba(120,200,255,.08);--linha:rgba(140,210,255,.28);--txt:#eef7ff;--mut:#9db9d4;--azul:#1e7fd9;--ceu:#6fd3ff}
*{box-sizing:border-box}body{margin:0;background:radial-gradient(900px 520px at 85% -10%,rgba(30,127,217,.45),transparent),radial-gradient(600px 400px at 0 110%,rgba(111,211,255,.18),transparent),var(--bg);color:var(--txt);font-family:system-ui,sans-serif;padding:28px}
header{display:flex;justify-content:space-between;flex-wrap:wrap;gap:14px;align-items:center}
h1{font-size:34px;margin:0}h1 span{background:linear-gradient(90deg,var(--azul),var(--ceu));-webkit-background-clip:text;background-clip:text;color:transparent}
.pilulas b{border:1px solid var(--linha);border-radius:999px;padding:7px 15px;font-size:13px;color:var(--mut)}.pilulas b.on{background:linear-gradient(90deg,var(--azul),var(--ceu));color:#04182b;border:0}
.fluxo{display:flex;gap:10px;flex-wrap:wrap;margin:26px 0}
.estado{flex:1;min-width:150px;background:var(--card);border:1px solid var(--linha);border-radius:20px;padding:18px;backdrop-filter:blur(10px);text-align:center}
.estado .n{font-size:46px;font-weight:800;color:var(--ceu);line-height:1}
.estado small{color:var(--mut);text-transform:uppercase;letter-spacing:.1em}
.grade{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px}
.cartao{background:var(--card);border:1px solid var(--linha);border-radius:22px;padding:20px;backdrop-filter:blur(10px)}
.numero{font-size:54px;font-weight:800;color:var(--ceu);line-height:1}
.rotulo{color:var(--mut);font-size:12px;text-transform:uppercase;letter-spacing:.1em}
.barra{height:14px;background:#10283f;border-radius:999px;overflow:hidden;margin-top:12px}
.barra i{display:block;height:100%;background:linear-gradient(90deg,var(--azul),var(--ceu));border-radius:999px}
.seg{border-bottom:1px dashed var(--linha);padding:9px 0}.seg b{color:var(--ceu)}
li{margin:7px 0;line-height:1.45}footer{color:var(--mut);margin-top:26px;font-size:13px}
</style></head><body>
<header><h1>ARA 294 · <span>Tradução Comunitária</span></h1>
<nav class="pilulas"><b class="on">Segmentos</b><b>Revisão</b><b>Glossário</b></nav></header>
<p id="sub" style="color:var(--mut)"></p>
<section class="fluxo" id="fluxo"></section>
<section class="grade">
 <article class="cartao"><div class="rotulo">Progresso</div><div class="numero" id="progresso">–</div><div class="barra"><i id="barraProgresso"></i></div></article>
 <article class="cartao"><div class="rotulo">Pontuação de qualidade</div><div class="numero" id="pontuacao">–</div><p style="color:var(--mut)">ponderada por status, penalizada por violações do glossário</p></article>
 <article class="cartao"><div class="rotulo">Fila de revisão</div><div class="numero" id="fila">–</div><p id="filaIds" style="color:var(--mut)"></p></article>
</section>
<section class="grade" style="margin-top:16px">
 <article class="cartao"><h2>Glossário</h2><div id="glossario"></div></article>
 <article class="cartao"><h2>Alertas</h2><ul id="alertas"></ul></article>
</section>
<footer>Local e privado: roda só em 127.0.0.1:2940, sem rede externa e sem crates. Nenhum texto sai da máquina.</footer>
<script>
fetch('/api/demo').then(r=>r.json()).then(a=>{
 document.getElementById('sub').textContent=a.projeto+' · '+a.de+' → '+a.para+' · '+a.total+' segmentos';
 const estados=[['pendentes',a.pendentes],['traduzidos',a.traduzidos],['revisados',a.revisados],['aprovados',a.aprovados]];
 document.getElementById('fluxo').innerHTML=estados.map(e=>'<div class="estado"><div class="n">'+e[1]+'</div><small>'+e[0]+'</small></div>').join('');
 document.getElementById('progresso').textContent=a.progresso+'%';
 document.getElementById('barraProgresso').style.width=a.progresso+'%';
 document.getElementById('pontuacao').textContent=a.pontuacao+'/100';
 document.getElementById('fila').textContent=a.filaRevisao.length;
 document.getElementById('filaIds').textContent=a.filaRevisao.length?'aguardando revisão: '+a.filaRevisao.join(', '):'nada aguardando revisão';
 document.getElementById('glossario').innerHTML=a.violacoesGlossario.length?a.violacoesGlossario.map(v=>'<div class="seg">⚠ '+v+'</div>').join(''):'<div class="seg">Glossário respeitado em todos os segmentos traduzidos.</div>';
 document.getElementById('alertas').innerHTML=(a.alertas.length?a.alertas:['Nenhum alerta estrutural.']).map(x=>'<li>'+x+'</li>').join('');
});
</script></body></html>"#;

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: {tipo}; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
}

fn tratar(mut stream: TcpStream) {
    let mut buf = [0u8; 8192];
    let mut dados = Vec::new();
    let mut tamanho_corpo: Option<usize> = None;
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                if tamanho_corpo.is_none() {
                    if let Some(fim) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                        let cab = String::from_utf8_lossy(&dados[..fim]).to_lowercase();
                        tamanho_corpo = Some(
                            cab.lines()
                                .find_map(|l| l.strip_prefix("content-length:"))
                                .and_then(|v| v.trim().parse::<usize>().ok())
                                .unwrap_or(0),
                        );
                        if dados.len() >= fim + 4 + tamanho_corpo.unwrap() {
                            break;
                        }
                    }
                } else if dados.len() > 1_000_000 {
                    break;
                }
                if let (Some(tc), Some(fim)) =
                    (tamanho_corpo, dados.windows(4).position(|w| w == b"\r\n\r\n"))
                {
                    if dados.len() >= fim + 4 + tc {
                        break;
                    }
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&dados).to_string();
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let corpo = texto.split("\r\n\r\n").nth(1).unwrap_or("");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara294\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, "200 OK", "application/json", &analise_json(&demo()))
        }
        ("POST", "/api/analisar") => {
            let resultado = analisar_json(corpo)
                .and_then(|v| entrada_de_json(&v))
                .map(|e| analise_json(&analisar(&e)));
            match resultado {
                Ok(json) => responder(&mut stream, "200 OK", "application/json", &json),
                Err(e) => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"erro\":\"{}\"}}", crate::json::escapar(&e)),
                ),
            }
        }
        _ => responder(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn criar_servidor(porta: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", porta))
}

pub fn servir_listener(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || tratar(s));
        }
    }
}

pub fn servir() {
    let listener = criar_servidor(PORTA).expect("porta 2940 livre");
    println!("ARA 294 · Tradução Comunitária em http://127.0.0.1:{PORTA}");
    servir_listener(listener);
}
