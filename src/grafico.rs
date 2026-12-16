//! Gráfico SVG determinístico (azul vidro), gerado pelo próprio código.

use crate::nucleo::demo;

pub fn grafico_svg() -> String {
    let a = demo();
    let glossario_ok = (100 - a.violacoes_glossario.len() as i64 * 20).max(0);
    let barras = [
        ("Progresso da tradução", a.progresso),
        ("Revisão concluída", a.revisao),
        ("Glossário respeitado", glossario_ok),
    ];
    let mut corpo = String::new();
    for (i, (rotulo, valor)) in barras.iter().enumerate() {
        let y = 78 + i * 68;
        let w = (valor * 430 / 100) as i64;
        corpo.push_str(&format!(
            "<text x=\"196\" y=\"{}\" fill=\"#dceeff\" font-size=\"15\" text-anchor=\"end\" font-family=\"sans-serif\">{rotulo}</text>\
             <rect x=\"210\" y=\"{y}\" width=\"430\" height=\"30\" rx=\"15\" fill=\"#10283f\"/>\
             <rect x=\"210\" y=\"{y}\" width=\"{w}\" height=\"30\" rx=\"15\" fill=\"url(#g)\"/>\
             <text x=\"{}\" y=\"{}\" fill=\"#8fd0ff\" font-size=\"16\" font-weight=\"bold\" font-family=\"sans-serif\">{valor}</text>",
            y + 22,
            222 + w,
            y + 22
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"300\" viewBox=\"0 0 720 300\">\n\
         <defs><linearGradient id=\"g\" x1=\"0\" x2=\"1\"><stop offset=\"0\" stop-color=\"#1e7fd9\"/><stop offset=\"1\" stop-color=\"#6fd3ff\"/></linearGradient></defs>\n\
         <rect width=\"720\" height=\"300\" rx=\"24\" fill=\"#071423\"/>\n\
         <text x=\"36\" y=\"44\" fill=\"#eef7ff\" font-size=\"21\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 294 · Tradução Comunitária — demo</text>\n\
         {corpo}\n\
         <text x=\"36\" y=\"278\" fill=\"#9db9d4\" font-size=\"13\" font-family=\"sans-serif\">{} segmentos · {} aprovados · pontuação {}/100</text>\n</svg>\n",
        a.total, a.aprovados, a.pontuacao
    )
}
