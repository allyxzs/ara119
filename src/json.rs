//! JSON mínimo (só stdlib): extrai número/texto de objeto plano e escapa.

pub fn escapar(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn depois_da_chave<'a>(json: &'a str, chave: &str) -> Option<&'a str> {
    let padrao = format!("\"{chave}\"");
    let pos = json.find(&padrao)? + padrao.len();
    let resto = json[pos..].trim_start();
    resto.strip_prefix(':').map(|r| r.trim_start())
}

pub fn numero(json: &str, chave: &str) -> Option<f64> {
    let resto = depois_da_chave(json, chave)?;
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

pub fn texto(json: &str, chave: &str) -> Option<String> {
    let resto = depois_da_chave(json, chave)?;
    let resto = resto.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(outro) => out.push(outro),
                None => return None,
            },
            c => out.push(c),
        }
    }
    None
}
