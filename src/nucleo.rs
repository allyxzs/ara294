//! ARA 294 — Tradução Comunitária: segmentos, revisão e glossário.
//! Traduções colaborativas com controle de qualidade local e determinístico.

use crate::json::{escapar, Valor};

#[derive(Debug, Clone)]
pub struct Segmento {
    pub id: String,
    pub original: String,
    pub traducao: String,
    pub status: String, // pendente | traduzido | revisado | aprovado
    pub tradutor: String,
    pub revisor: String,
}

#[derive(Debug, Clone)]
pub struct Entrada {
    pub projeto: String,
    pub de: String,
    pub para: String,
    pub segmentos: Vec<Segmento>,
    pub glossario: Vec<(String, String)>, // termo -> tradução esperada
    pub token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Analise {
    pub projeto: String,
    pub de: String,
    pub para: String,
    pub total: usize,
    pub pendentes: usize,
    pub traduzidos: usize,
    pub revisados: usize,
    pub aprovados: usize,
    pub progresso: i64,     // % com alguma tradução
    pub revisao: i64,       // % revisado ou aprovado
    pub pontuacao: i64,     // 0–100 ponderado, penalizado por violações
    pub violacoes_glossario: Vec<String>,
    pub alertas: Vec<String>,
    pub fila_revisao: Vec<String>, // ids traduzidos aguardando revisão
    pub token_mascarado: Option<String>,
}

pub fn mascarar_segredo(s: &Option<String>) -> Option<String> {
    s.as_ref().map(|t| {
        if t.chars().count() <= 4 {
            "****".to_string()
        } else {
            let ini: String = t.chars().take(2).collect();
            let fim: String = t.chars().rev().take(2).collect::<String>().chars().rev().collect();
            format!("{ini}****{fim}")
        }
    })
}

pub fn entrada_de_json(v: &Valor) -> Result<Entrada, String> {
    let projeto = v.get("projeto").map(|x| x.texto()).unwrap_or("");
    if projeto.trim().is_empty() {
        return Err("projeto é obrigatório".into());
    }
    let segmentos: Vec<Segmento> = v
        .get("segmentos")
        .map(|s| s.lista())
        .unwrap_or(&[])
        .iter()
        .map(|s| Segmento {
            id: s.get("id").map(|x| x.texto().to_string()).unwrap_or_default(),
            original: s.get("original").map(|x| x.texto().to_string()).unwrap_or_default(),
            traducao: s.get("traducao").map(|x| x.texto().to_string()).unwrap_or_default(),
            status: s.get("status").map(|x| x.texto().to_string()).unwrap_or_else(|| "pendente".into()),
            tradutor: s.get("tradutor").map(|x| x.texto().to_string()).unwrap_or_default(),
            revisor: s.get("revisor").map(|x| x.texto().to_string()).unwrap_or_default(),
        })
        .collect();
    if segmentos.is_empty() {
        return Err("segmentos não pode ser vazio".into());
    }
    for s in &segmentos {
        if !matches!(s.status.as_str(), "pendente" | "traduzido" | "revisado" | "aprovado") {
            return Err(format!("status inválido no segmento {}: {}", s.id, s.status));
        }
    }
    let glossario = v
        .get("glossario")
        .map(|g| g.lista())
        .unwrap_or(&[])
        .iter()
        .map(|g| {
            (
                g.get("termo").map(|x| x.texto().to_string()).unwrap_or_default(),
                g.get("traducaoEsperada").map(|x| x.texto().to_string()).unwrap_or_default(),
            )
        })
        .collect();
    Ok(Entrada {
        projeto: projeto.to_string(),
        de: v.get("de").map(|x| x.texto().to_string()).unwrap_or_else(|| "pt".into()),
        para: v.get("para").map(|x| x.texto().to_string()).unwrap_or_else(|| "es".into()),
        segmentos,
        glossario,
        token: v.get("token").map(|x| x.texto().to_string()).filter(|t| !t.is_empty()),
    })
}

pub fn analisar(e: &Entrada) -> Analise {
    let total = e.segmentos.len();
    let conta = |st: &str| e.segmentos.iter().filter(|s| s.status == st).count();
    let (pendentes, traduzidos, revisados, aprovados) =
        (conta("pendente"), conta("traduzido"), conta("revisado"), conta("aprovado"));
    let pct = |n: usize| if total == 0 { 0 } else { (n as f64 / total as f64 * 100.0).round() as i64 };

    let mut violacoes = Vec::new();
    let mut alertas = Vec::new();
    for s in &e.segmentos {
        let orig = s.original.to_lowercase();
        let trad = s.traducao.to_lowercase();
        if !s.traducao.trim().is_empty() {
            for (termo, esperada) in &e.glossario {
                if orig.contains(&termo.to_lowercase()) && !trad.contains(&esperada.to_lowercase()) {
                    violacoes.push(format!(
                        "{}: termo '{}' deveria virar '{}' no glossário",
                        s.id, termo, esperada
                    ));
                }
            }
            if s.traducao.trim() == s.original.trim() {
                alertas.push(format!("{}: tradução idêntica ao original (não traduzido?)", s.id));
            } else if (s.traducao.chars().count() as f64) < 0.4 * (s.original.chars().count() as f64) {
                alertas.push(format!("{}: tradução muito mais curta que o original — conferir corte", s.id));
            }
        }
        if matches!(s.status.as_str(), "revisado" | "aprovado") && s.revisor.trim().is_empty() {
            alertas.push(format!("{}: marcado como {} sem revisor registrado", s.id, s.status));
        }
        if s.status == "pendente" && !s.traducao.trim().is_empty() {
            alertas.push(format!("{}: tem tradução mas continua pendente — atualizar o status", s.id));
        }
    }

    let base = if total == 0 {
        0
    } else {
        ((aprovados as f64 * 100.0 + revisados as f64 * 75.0 + traduzidos as f64 * 40.0)
            / total as f64)
            .round() as i64
    };
    let pontuacao = (base - violacoes.len() as i64 * 5).clamp(0, 100);

    Analise {
        projeto: e.projeto.clone(),
        de: e.de.clone(),
        para: e.para.clone(),
        total,
        pendentes,
        traduzidos,
        revisados,
        aprovados,
        progresso: pct(total - pendentes),
        revisao: pct(revisados + aprovados),
        pontuacao,
        violacoes_glossario: violacoes,
        alertas,
        fila_revisao: e
            .segmentos
            .iter()
            .filter(|s| s.status == "traduzido")
            .map(|s| s.id.clone())
            .collect(),
        token_mascarado: mascarar_segredo(&e.token),
    }
}

pub fn entrada_demo() -> Entrada {
    let seg = |id: &str, o: &str, t: &str, st: &str, tr: &str, rv: &str| Segmento {
        id: id.into(),
        original: o.into(),
        traducao: t.into(),
        status: st.into(),
        tradutor: tr.into(),
        revisor: rv.into(),
    };
    Entrada {
        projeto: "Guia da comunidade — boas-vindas".into(),
        de: "pt".into(),
        para: "es".into(),
        segmentos: vec![
            seg("s01", "Bem-vindo à comunidade!", "¡Bienvenido a la comunidad!", "aprovado", "Ana", "Bruno"),
            seg("s02", "O encontro acontece toda sexta-feira.", "El encuentro es cada viernes.", "aprovado", "Ana", "Bruno"),
            seg("s03", "Traga um prato para compartilhar.", "Trae un plato para compartir.", "revisado", "Clara", "Bruno"),
            seg("s04", "O anfitrião recebe as pessoas novas na porta.", "El anfitrión recibe a las personas nuevas en la puerta.", "revisado", "Clara", "Ana"),
            seg("s05", "Respeite o código de conduta do grupo.", "Respeta las normas del grupo.", "traduzido", "Diego", ""),
            seg("s06", "As fotos só são publicadas com consentimento.", "Las fotos solo se publican con consentimiento.", "traduzido", "Diego", ""),
            seg("s07", "A biblioteca comunitária abre às nove.", "La biblioteca comunitaria abre a las nueve.", "traduzido", "Ana", ""),
            seg("s08", "Quem chega pela primeira vez ganha um crachá.", "", "pendente", "", ""),
            seg("s09", "O mutirão de limpeza é no último sábado do mês.", "", "pendente", "", ""),
            seg("s10", "Dúvidas? Fale com a equipe de acolhida.", "¿Dudas? Habla con el equipo de bienvenida.", "aprovado", "Clara", "Ana"),
        ],
        glossario: vec![
            ("comunidade".into(), "comunidad".into()),
            ("anfitrião".into(), "anfitrión".into()),
            ("código de conduta".into(), "código de conducta".into()),
            ("acolhida".into(), "acogida".into()),
        ],
        token: Some("glossario-secreto-demo-294".into()),
    }
}

pub fn demo() -> Analise {
    analisar(&entrada_demo())
}

pub fn texto_demo(a: &Analise) -> String {
    let mut l = vec![
        format!("ARA 294 · Tradução Comunitária — {} ({} → {})", a.projeto, a.de, a.para),
        format!(
            "Segmentos: {} · pendentes {} · traduzidos {} · revisados {} · aprovados {}",
            a.total, a.pendentes, a.traduzidos, a.revisados, a.aprovados
        ),
        format!("Progresso {}% · revisão {}% · pontuação de qualidade {}/100", a.progresso, a.revisao, a.pontuacao),
    ];
    if !a.fila_revisao.is_empty() {
        l.push(format!("Fila de revisão: {}", a.fila_revisao.join(", ")));
    }
    for v in &a.violacoes_glossario {
        l.push(format!("  ⚠ glossário: {v}"));
    }
    for alerta in &a.alertas {
        l.push(format!("  ⚠ {alerta}"));
    }
    if let Some(t) = &a.token_mascarado {
        l.push(format!("Token do glossário (mascarado): {t}"));
    }
    l.join("\n")
}

pub fn analise_json(a: &Analise) -> String {
    let lista = |itens: &[String]| {
        itens.iter().map(|i| format!("\"{}\"", escapar(i))).collect::<Vec<_>>().join(",")
    };
    format!(
        "{{\"projeto\":\"{}\",\"de\":\"{}\",\"para\":\"{}\",\"total\":{},\"pendentes\":{},\"traduzidos\":{},\"revisados\":{},\"aprovados\":{},\"progresso\":{},\"revisao\":{},\"pontuacao\":{},\"violacoesGlossario\":[{}],\"alertas\":[{}],\"filaRevisao\":[{}],\"tokenMascarado\":{}}}",
        escapar(&a.projeto), escapar(&a.de), escapar(&a.para), a.total, a.pendentes,
        a.traduzidos, a.revisados, a.aprovados, a.progresso, a.revisao, a.pontuacao,
        lista(&a.violacoes_glossario), lista(&a.alertas), lista(&a.fila_revisao),
        a.token_mascarado.as_ref().map(|t| format!("\"{}\"", escapar(t))).unwrap_or_else(|| "null".into())
    )
}
