//! Gráfico SVG determinístico: a escala tipográfica da demo desenhada
//! em tamanhos reais, com os tons da cor principal.

use crate::nucleo::{demo, DATA_REFERENCIA};

pub fn gerar_grafico() -> String {
    let s = demo();
    let w = 820;
    let mut y = 120.0f64;
    let mut linhas = String::new();
    for d in s.tipografia.iter().rev() {
        let tamanho = d.px.min(56.0);
        linhas.push_str(&format!(
            "<text x=\"36\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"{:.0}\" \
             font-weight=\"bold\" fill=\"#faf5ff\">Design essencial</text>\
             <text x=\"640\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"13\" \
             fill=\"#f0abfc\">{} · {}px</text>\n",
            y, tamanho, y, d.nome, d.px
        ));
        y += tamanho + 26.0;
    }
    let h = (y + 110.0) as i32;
    let mut tons = String::new();
    for (i, tom) in s.harmonias.tons.iter().enumerate() {
        tons.push_str(&format!(
            "<rect x=\"{}\" y=\"{:.0}\" width=\"112\" height=\"44\" rx=\"12\" fill=\"{}\"/>\n",
            36 + i * 124,
            y + 6.0,
            tom
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
         viewBox=\"0 0 {w} {h}\">\n\
         <defs><linearGradient id=\"aquarela\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#ec4899\"/><stop offset=\"0.5\" stop-color=\"#f59e0b\"/>\
         <stop offset=\"1\" stop-color=\"#38bdf8\"/></linearGradient></defs>\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#050505\"/>\n\
         <rect x=\"0\" y=\"0\" width=\"14\" height=\"{h}\" fill=\"url(#aquarela)\"/>\n\
         <text x=\"36\" y=\"46\" font-family=\"sans-serif\" font-size=\"24\" \
         font-weight=\"bold\" fill=\"#faf5ff\">ARA 119 · Design Essencial</text>\n\
         <text x=\"36\" y=\"72\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#d8b4fe\">\
         Escala tipográfica base {}px × razão {} · tons de {}</text>\n\
         {linhas}{tons}\
         <text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#a78bca\">\
         Gerado pelo próprio código · demo de {DATA_REFERENCIA} · nada sai desta máquina</text>\n\
         </svg>\n",
        s.base_px,
        s.razao,
        s.harmonias.base,
        h - 18
    )
}
