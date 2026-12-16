use std::io::{Read, Write};
use std::net::TcpStream;

use ara294::grafico::grafico_svg;
use ara294::json::analisar_json;
use ara294::nucleo::{analisar, analise_json, demo, entrada_de_json, entrada_demo};
use ara294::web::{criar_servidor, servir_listener};

#[test]
fn demo_contagens_e_progresso() {
    let a = demo();
    assert_eq!(a.total, 10);
    assert_eq!(a.pendentes, 2);
    assert_eq!(a.traduzidos, 3);
    assert_eq!(a.revisados, 2);
    assert_eq!(a.aprovados, 3);
    assert_eq!(a.progresso, 80);
    assert_eq!(a.revisao, 50);
    assert_eq!(a.fila_revisao, vec!["s05", "s06", "s07"]);
}

#[test]
fn glossario_pega_violacoes_e_penaliza() {
    let a = demo();
    assert_eq!(a.violacoes_glossario.len(), 2); // s05 código de conduta, s10 acolhida
    assert!(a.violacoes_glossario[0].contains("código de conducta"));
    // base (3*100 + 2*75 + 3*40)/10 = 57; menos 2*5 de penalidade
    assert_eq!(a.pontuacao, 47);
}

#[test]
fn alertas_estruturais() {
    let mut e = entrada_demo();
    e.segmentos[0].revisor.clear(); // aprovado sem revisor
    e.segmentos[7].traducao = "Quien llega por primera vez recibe una credencial.".into(); // pendente com tradução
    let a = analisar(&e);
    assert!(a.alertas.iter().any(|x| x.contains("sem revisor")));
    assert!(a.alertas.iter().any(|x| x.contains("continua pendente")));
}

#[test]
fn token_mascarado_no_json() {
    let json = analise_json(&demo());
    assert!(!json.contains("glossario-secreto"));
    assert!(json.contains("gl****94"));
}

#[test]
fn entrada_json_invalida() {
    let v = analisar_json(r#"{"projeto":"x","segmentos":[{"id":"a","status":"voando"}]}"#).unwrap();
    assert!(entrada_de_json(&v).is_err());
    assert!(analisar_json("{quebrado").is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Progresso da tradução"));
}

fn pedir(porta: u16, requisicao: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(requisicao.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let listener = criar_servidor(0).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir_listener(listener));

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains(r#"{"ok":true,"agente":"ara294","porta":2940}"#), "{health}");
    let demo_resp = pedir(porta, "GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo_resp.contains("\"progresso\":80"), "{demo_resp}");
    let pagina = pedir(porta, "GET / HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(pagina.contains("Tradução Comunitária"));

    let corpo = r#"{"projeto":"Teste","de":"pt","para":"en","segmentos":[{"id":"a","original":"Olá, comunidade","traducao":"Hello, community","status":"aprovado","tradutor":"Ana","revisor":"Bruno"}],"glossario":[{"termo":"comunidade","traducaoEsperada":"community"}]}"#;
    let post = pedir(
        porta,
        &format!("POST /api/analisar HTTP/1.1\r\nhost: x\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}", corpo.len(), corpo),
    );
    assert!(post.contains("\"pontuacao\":100"), "{post}");
}
