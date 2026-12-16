//! JSON mínimo (parser + escape) só com a biblioteca padrão.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> &str {
        match self {
            Valor::Texto(s) => s,
            _ => "",
        }
    }
    pub fn lista(&self) -> &[Valor] {
        match self {
            Valor::Lista(l) => l,
            _ => &[],
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espera(&mut self, b: u8) -> Result<(), String> {
        self.espacos();
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{}' na posição {}", b as char, self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.bytes.get(self.pos) {
            Some(b'{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.espacos();
                if self.bytes.get(self.pos) == Some(&b'}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto deve ser texto".into()),
                    };
                    self.espera(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.bytes.get(self.pos) {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err("esperado ',' ou '}' em objeto".into()),
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.espacos();
                if self.bytes.get(self.pos) == Some(&b']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.bytes.get(self.pos) {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err("esperado ',' ou ']' em lista".into()),
                    }
                }
            }
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => self.literal("true", Valor::Bool(true)),
            Some(b'f') => self.literal("false", Valor::Bool(false)),
            Some(b'n') => self.literal("null", Valor::Nulo),
            Some(_) => self.numero(),
            None => Err("fim inesperado do JSON".into()),
        }
    }
    fn literal(&mut self, lit: &str, v: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(v)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido".to_string())?
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| "número inválido".to_string())
    }
    fn texto(&mut self) -> Result<String, String> {
        self.espera(b'"')?;
        let mut out = String::new();
        loop {
            match self.bytes.get(self.pos) {
                None => return Err("texto não fechado".into()),
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.bytes.get(self.pos) {
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        Some(b'r') => out.push('\r'),
                        Some(b'u') => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos + 1..self.pos + 5).ok_or("escape \\u curto")?,
                            )
                            .map_err(|_| "escape \\u inválido")?;
                            let n = u32::from_str_radix(hex, 16).map_err(|_| "escape \\u inválido")?;
                            out.push(char::from_u32(n).unwrap_or('\u{fffd}'));
                            self.pos += 4;
                        }
                        Some(&c) => out.push(c as char),
                        None => return Err("escape incompleto".into()),
                    }
                    self.pos += 1;
                }
                Some(_) => {
                    let resto = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "UTF-8 inválido")?;
                    let c = resto.chars().next().ok_or("fim inesperado")?;
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }
}

pub fn analisar_json(s: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: s.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err("conteúdo extra após o JSON".into());
    }
    Ok(v)
}
