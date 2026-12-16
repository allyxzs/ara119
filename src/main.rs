//! CLI do ARA 119 · Design Essencial.
//!
//!   bin/ara119 demo [--json]
//!   bin/ara119 escala exemplo/design.json [--json]
//!   bin/ara119 grafico [arquivo]
//!   bin/ara119 serve [--porta 1190]

use ara119::grafico::gerar_grafico;
use ara119::json;
use ara119::nucleo::{demo, montar_sistema, relatorio_demo, sistema_json, PORTA, VERSAO};
use ara119::web::servir;
use std::process::ExitCode;

const AJUDA: &str = "ARA 119 · Design Essencial\n\
Cor, tipografia e espaçamento para não-designers.\n\n\
Uso:\n  ./bin/ara119 demo                  demonstração offline\n  \
./bin/ara119 demo --json           a mesma demo em JSON\n  \
./bin/ara119 escala <arq.json>     monta o sistema do arquivo\n  \
./bin/ara119 grafico [arq.svg]     escala tipográfica em SVG\n  \
./bin/ara119 serve                 painel em http://127.0.0.1:1190/\n  \
./bin/ara119 --version             versão\n\n\
Arquivo de escala: {\"base_px\":16,\"razao\":1.25,\"unidade_espaco\":8,\"cor\":\"#7C3AED\"}\n\
Tudo local: nada sai desta máquina.\n";

fn executar(args: &[String]) -> Result<i32, String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "help" | "--help" | "-h" => {
            print!("{AJUDA}");
            Ok(0)
        }
        "--version" | "-v" | "version" => {
            println!("ara119 {VERSAO}");
            Ok(0)
        }
        "demo" => {
            let sistema = demo();
            if resto.iter().any(|a| a == "--json") {
                println!("{{\"ok\":true,\"sistema\":{}}}", sistema_json(&sistema));
            } else {
                print!("{}", relatorio_demo(&sistema));
            }
            Ok(0)
        }
        "escala" => {
            let arquivo = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .ok_or("uso: escala <arquivo.json>")?;
            let conteudo = std::fs::read_to_string(arquivo)
                .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
            let sistema = montar_sistema(
                json::numero(&conteudo, "base_px").unwrap_or(16.0),
                json::numero(&conteudo, "razao").unwrap_or(1.25),
                json::numero(&conteudo, "unidade_espaco").unwrap_or(8.0),
                &json::texto(&conteudo, "cor").unwrap_or_else(|| "#7C3AED".to_string()),
            )?;
            if resto.iter().any(|a| a == "--json") {
                println!("{{\"ok\":true,\"sistema\":{}}}", sistema_json(&sistema));
            } else {
                print!("{}", relatorio_demo(&sistema));
            }
            Ok(0)
        }
        "grafico" => {
            let svg = gerar_grafico();
            match resto.iter().find(|a| !a.starts_with("--")) {
                Some(destino) => {
                    std::fs::write(destino, svg)
                        .map_err(|e| format!("não consegui gravar {destino}: {e}"))?;
                    println!("gráfico em {destino}");
                }
                None => print!("{svg}"),
            }
            Ok(0)
        }
        "serve" => {
            let porta = resto
                .windows(2)
                .find(|j| j[0] == "--porta")
                .map(|j| j[1].parse::<u16>().map_err(|_| format!("porta inválida: {}", j[1])))
                .transpose()?
                .unwrap_or(PORTA);
            servir(porta)?;
            Ok(0)
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n");
            print!("{AJUDA}");
            Ok(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(codigo) => ExitCode::from(codigo as u8),
        Err(erro) => {
            eprintln!("erro: {erro}");
            ExitCode::from(1)
        }
    }
}
