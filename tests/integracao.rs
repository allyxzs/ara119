use ara119::grafico::gerar_grafico;
use ara119::json;
use ara119::nucleo::*;
use ara119::web::pagina_html;

#[test]
fn escala_cresce_pela_razao() {
    let escala = escala_tipografica(16.0, 1.25).unwrap();
    assert_eq!(escala.len(), 7);
    let corpo = escala.iter().find(|d| d.nome == "corpo").unwrap();
    assert_eq!(corpo.px, 16.0);
    let titulo = escala.iter().find(|d| d.nome == "título").unwrap();
    assert_eq!(titulo.px, 31.3); // 16 × 1.25³ = 31.25 → 31.3
    for par in escala.windows(2) {
        assert!(par[1].px > par[0].px);
    }
}

#[test]
fn escala_valida_faixas() {
    assert!(escala_tipografica(9.0, 1.25).is_err());
    assert!(escala_tipografica(16.0, 1.0).is_err());
    assert!(escala_tipografica(16.0, 2.0).is_err());
}

#[test]
fn espacamento_so_4_ou_8() {
    let esp = escala_espacamento(8.0).unwrap();
    assert_eq!(esp[0].1, 4.0);
    assert_eq!(esp[7].1, 96.0);
    assert!(escala_espacamento(5.0).is_err());
}

#[test]
fn harmonias_do_roxo() {
    let h = harmonias("#7C3AED").unwrap();
    assert_eq!(h.base, "#7C3AED");
    // Complementar gira 180°: roxo → verde-amarelado.
    assert_ne!(h.complementar, h.base);
    assert_eq!(h.tons.len(), 6);
    assert!(harmonias("roxo").is_err());
}

#[test]
fn hsl_ida_e_volta() {
    let (r, g, b) = hex_para_rgb("#38BDF8").unwrap();
    let (h, s, l) = rgb_para_hsl(r, g, b);
    assert_eq!(hsl_para_hex(h, s, l), "#38BDF8");
}

#[test]
fn contraste_preto_branco_21() {
    assert_eq!(contraste("#000000", "#FFFFFF").unwrap(), 21.0);
    assert_eq!(contraste("#7C3AED", "#7C3AED").unwrap(), 1.0);
}

#[test]
fn demo_deterministica_com_dicas() {
    let s = demo();
    assert_eq!(s.tipografia.len(), 7);
    assert_eq!(sistema_json(&s), sistema_json(&demo()));
    assert!(relatorio_demo(&s).contains("Escala tipográfica"));
    assert!(!s.dicas.is_empty());
}

#[test]
fn grafico_deterministico() {
    let svg = gerar_grafico();
    assert_eq!(svg, gerar_grafico());
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("Design essencial"));
}

#[test]
fn json_minimo_extrai_campos() {
    let texto = r##"{"base_px":18,"razao":1.333,"cor":"#EC4899"}"##;
    assert_eq!(json::numero(texto, "base_px"), Some(18.0));
    assert_eq!(json::numero(texto, "razao"), Some(1.333));
    assert_eq!(json::texto(texto, "cor").as_deref(), Some("#EC4899"));
    assert_eq!(json::numero(texto, "ausente"), None);
}

#[test]
fn pagina_tem_sliders_e_escala() {
    let html = pagina_html();
    assert!(html.contains("Design"));
    assert!(html.contains("type=\"range\""));
    assert!(html.contains("127.0.0.1:1190"));
    assert!(html.contains("manchete"));
}

#[test]
fn servidor_responde_health_demo_e_escala() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    let porta = ara119::web::iniciar(0).unwrap();
    let pedir = |pedido: &str| -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        stream.write_all(pedido.as_bytes()).unwrap();
        let mut resposta = String::new();
        stream.read_to_string(&mut resposta).unwrap();
        resposta
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara119\""));
    assert!(health.contains("\"porta\":1190"));
    let demo = pedir("GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo.contains("tipografia"));
    let corpo = "{\"base_px\":18,\"razao\":1.333,\"unidade_espaco\":4,\"cor\":\"#EC4899\"}";
    let escala = pedir(&format!(
        "POST /api/escala HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(escala.contains("\"ok\":true"));
    assert!(escala.contains("#EC4899"));
    let pagina = pedir("GET / HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(pagina.contains("Design Essencial"));
    let nada = pedir("GET /nada HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(nada.contains("404"));
}
