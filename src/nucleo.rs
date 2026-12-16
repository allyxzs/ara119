//! Núcleo do ARA 119 · Design Essencial.
//!
//! Cor, tipografia e espaçamento para não-designers, com contas de
//! verdade: escala tipográfica modular, escala de espaçamento em
//! múltiplos, harmonias de cor em HSL e contraste. Só stdlib.

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 1190;
pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Debug, Clone, PartialEq)]
pub struct Degrau {
    pub nome: &'static str,
    pub px: f64,
    pub rem: f64,
    pub uso: &'static str,
}

/// Escala tipográfica modular: cada degrau = base × razão^n.
/// Degraus de -1 (legenda) a +5 (título de capa).
pub fn escala_tipografica(base_px: f64, razao: f64) -> Result<Vec<Degrau>, String> {
    if !(10.0..=24.0).contains(&base_px) {
        return Err(format!("base deve ficar entre 10 e 24px (veio {base_px})"));
    }
    if !(1.05..=1.8).contains(&razao) {
        return Err(format!("razão deve ficar entre 1.05 e 1.8 (veio {razao})"));
    }
    let degraus: [(i32, &str, &str); 7] = [
        (-1, "legenda", "notas, rodapés, etiquetas"),
        (0, "corpo", "texto principal de leitura"),
        (1, "destaque", "introduções e chamadas curtas"),
        (2, "subtítulo", "títulos de seção menores"),
        (3, "título", "títulos de seção"),
        (4, "manchete", "título da página"),
        (5, "capa", "número-herói e capa"),
    ];
    Ok(degraus
        .iter()
        .map(|(n, nome, uso)| {
            let px = base_px * razao.powi(*n);
            Degrau {
                nome,
                px: (px * 10.0).round() / 10.0,
                rem: ((px / 16.0) * 1000.0).round() / 1000.0,
                uso,
            }
        })
        .collect())
}

/// Nome amigável das razões clássicas.
pub fn nome_da_razao(razao: f64) -> &'static str {
    let classicas = [
        (1.125, "segunda maior — discreta, boa para painéis"),
        (1.2, "terça menor — equilibrada, a mais versátil"),
        (1.25, "terça maior — presença sem exagero"),
        (1.333, "quarta perfeita — títulos marcantes"),
        (1.5, "quinta perfeita — dramática, poucas palavras"),
        (1.618, "proporção áurea — clássica e espaçosa"),
    ];
    classicas
        .iter()
        .min_by(|a, b| (a.0 - razao).abs().partial_cmp(&(b.0 - razao).abs()).unwrap())
        .map(|c| c.1)
        .unwrap_or("")
}

/// Escala de espaçamento: múltiplos da unidade (4 ou 8px).
pub fn escala_espacamento(unidade: f64) -> Result<Vec<(String, f64)>, String> {
    if unidade != 4.0 && unidade != 8.0 {
        return Err(format!("unidade de espaçamento deve ser 4 ou 8px (veio {unidade})"));
    }
    let multiplicadores = [0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0];
    Ok(multiplicadores
        .iter()
        .enumerate()
        .map(|(i, m)| (format!("esp-{}", i + 1), unidade * m))
        .collect())
}

pub fn hex_para_rgb(cor: &str) -> Result<(u8, u8, u8), String> {
    let h = cor.trim().trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("cor inválida: {cor} (use #RRGGBB)"));
    }
    let parte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|_| "cor inválida".to_string());
    Ok((parte(0)?, parte(2)?, parte(4)?))
}

pub fn rgb_para_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// RGB → HSL (h em graus 0–360, s e l em 0–1).
pub fn rgb_para_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    ((h + 360.0) % 360.0, s, l)
}

pub fn hsl_para_hex(h: f64, s: f64, l: f64) -> String {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let canal = |v: f64| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgb_para_hex(canal(r), canal(g), canal(b))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Harmonias {
    pub base: String,
    pub complementar: String,
    pub analogas: [String; 2],
    pub triade: [String; 2],
    pub tons: Vec<String>,
}

/// Harmonias clássicas a partir de uma cor: complementar (+180°),
/// análogas (±30°), tríade (±120°) e tons (mesma matiz, luz variada).
pub fn harmonias(cor: &str) -> Result<Harmonias, String> {
    let (r, g, b) = hex_para_rgb(cor)?;
    let (h, s, l) = rgb_para_hsl(r, g, b);
    Ok(Harmonias {
        base: rgb_para_hex(r, g, b),
        complementar: hsl_para_hex(h + 180.0, s, l),
        analogas: [hsl_para_hex(h - 30.0, s, l), hsl_para_hex(h + 30.0, s, l)],
        triade: [hsl_para_hex(h + 120.0, s, l), hsl_para_hex(h + 240.0, s, l)],
        tons: [0.15, 0.3, 0.45, 0.6, 0.75, 0.9]
            .iter()
            .map(|&luz| hsl_para_hex(h, s, luz))
            .collect(),
    })
}

/// Razão de contraste WCAG entre duas cores (1.0 a 21.0).
pub fn contraste(a: &str, b: &str) -> Result<f64, String> {
    fn luminancia(cor: &str) -> Result<f64, String> {
        let (r, g, b) = hex_para_rgb(cor)?;
        let canal = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        Ok(0.2126 * canal(r) + 0.7152 * canal(g) + 0.0722 * canal(b))
    }
    let (l1, l2) = (luminancia(a)?, luminancia(b)?);
    let (claro, escuro) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    Ok(((claro + 0.05) / (escuro + 0.05) * 100.0).round() / 100.0)
}

#[derive(Debug, Clone)]
pub struct Sistema {
    pub base_px: f64,
    pub razao: f64,
    pub nome_razao: &'static str,
    pub unidade_espaco: f64,
    pub tipografia: Vec<Degrau>,
    pub espacamentos: Vec<(String, f64)>,
    pub harmonias: Harmonias,
    pub contraste_no_branco: f64,
    pub contraste_no_preto: f64,
    pub dicas: Vec<String>,
}

/// Monta o mini-sistema de design completo a partir de 4 decisões.
pub fn montar_sistema(
    base_px: f64,
    razao: f64,
    unidade_espaco: f64,
    cor: &str,
) -> Result<Sistema, String> {
    let tipografia = escala_tipografica(base_px, razao)?;
    let espacamentos = escala_espacamento(unidade_espaco)?;
    let harmonias = harmonias(cor)?;
    let contraste_no_branco = contraste(cor, "#FFFFFF")?;
    let contraste_no_preto = contraste(cor, "#000000")?;
    let mut dicas = Vec::new();
    if contraste_no_branco >= 4.5 {
        dicas.push(format!(
            "Sua cor funciona como texto sobre branco ({contraste_no_branco}:1, passa no AA)."
        ));
    } else if contraste_no_preto >= 4.5 {
        dicas.push(format!(
            "Sua cor pede fundo escuro: sobre preto rende {contraste_no_preto}:1; sobre branco, só {contraste_no_branco}:1."
        ));
    } else {
        dicas.push(
            "Sua cor é de destaque, não de texto: use em botões grandes e detalhes, não em parágrafos."
                .to_string(),
        );
    }
    dicas.push(format!(
        "Use no máximo 3 degraus da escala por tela e espaçamentos só da régua de {}px.",
        unidade_espaco as i32
    ));
    dicas.push(
        "60% cor neutra, 30% cor de apoio, 10% sua cor principal: a regra que salva qualquer tela."
            .to_string(),
    );
    Ok(Sistema {
        base_px,
        razao,
        nome_razao: nome_da_razao(razao),
        unidade_espaco,
        tipografia,
        espacamentos,
        harmonias,
        contraste_no_branco,
        contraste_no_preto,
        dicas,
    })
}

pub fn demo() -> Sistema {
    montar_sistema(16.0, 1.25, 8.0, "#7C3AED").expect("demo válida")
}

fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

pub fn sistema_json(s: &Sistema) -> String {
    let tipo: Vec<String> = s
        .tipografia
        .iter()
        .map(|d| {
            format!(
                "{{\"nome\":\"{}\",\"px\":{},\"rem\":{},\"uso\":\"{}\"}}",
                d.nome,
                fmt_num(d.px),
                fmt_num(d.rem),
                d.uso
            )
        })
        .collect();
    let esp: Vec<String> = s
        .espacamentos
        .iter()
        .map(|(n, v)| format!("{{\"nome\":\"{n}\",\"px\":{}}}", fmt_num(*v)))
        .collect();
    let tons: Vec<String> = s.harmonias.tons.iter().map(|t| format!("\"{t}\"")).collect();
    let dicas: Vec<String> = s
        .dicas
        .iter()
        .map(|d| format!("\"{}\"", d.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect();
    format!(
        "{{\"base_px\":{},\"razao\":{},\"nome_razao\":\"{}\",\"unidade_espaco\":{},\
         \"tipografia\":[{}],\"espacamentos\":[{}],\
         \"harmonias\":{{\"base\":\"{}\",\"complementar\":\"{}\",\
         \"analogas\":[\"{}\",\"{}\"],\"triade\":[\"{}\",\"{}\"],\"tons\":[{}]}},\
         \"contraste_no_branco\":{},\"contraste_no_preto\":{},\"dicas\":[{}]}}",
        fmt_num(s.base_px),
        fmt_num(s.razao),
        s.nome_razao,
        fmt_num(s.unidade_espaco),
        tipo.join(","),
        esp.join(","),
        s.harmonias.base,
        s.harmonias.complementar,
        s.harmonias.analogas[0],
        s.harmonias.analogas[1],
        s.harmonias.triade[0],
        s.harmonias.triade[1],
        tons.join(","),
        fmt_num(s.contraste_no_branco),
        fmt_num(s.contraste_no_preto),
        dicas.join(","),
    )
}

pub fn relatorio_demo(s: &Sistema) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "ARA 119 · Design Essencial — demo offline ({DATA_REFERENCIA})\n"
    ));
    out.push_str(&format!(
        "Base {}px · razão {} ({}) · espaçamento em múltiplos de {}px · cor {}\n\n",
        fmt_num(s.base_px),
        fmt_num(s.razao),
        s.nome_razao,
        fmt_num(s.unidade_espaco),
        s.harmonias.base
    ));
    out.push_str("Escala tipográfica:\n");
    for d in &s.tipografia {
        out.push_str(&format!(
            "  {:<11} {:>6}px  {:>6}rem  {}\n",
            d.nome,
            fmt_num(d.px),
            fmt_num(d.rem),
            d.uso
        ));
    }
    out.push_str("\nEspaçamentos: ");
    out.push_str(
        &s.espacamentos
            .iter()
            .map(|(_, v)| format!("{}px", fmt_num(*v)))
            .collect::<Vec<_>>()
            .join(" · "),
    );
    out.push_str(&format!(
        "\n\nHarmonias de {}: complementar {}, análogas {} e {}, tríade {} e {}\n",
        s.harmonias.base,
        s.harmonias.complementar,
        s.harmonias.analogas[0],
        s.harmonias.analogas[1],
        s.harmonias.triade[0],
        s.harmonias.triade[1]
    ));
    out.push_str(&format!(
        "Contraste da cor: {}:1 sobre branco · {}:1 sobre preto\n\n",
        fmt_num(s.contraste_no_branco),
        fmt_num(s.contraste_no_preto)
    ));
    for dica in &s.dicas {
        out.push_str(&format!("  - {dica}\n"));
    }
    out
}
