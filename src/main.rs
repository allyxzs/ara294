use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("ajuda");
    match cmd {
        "--version" | "versao" => println!("ara294 1.0.0"),
        "demo" => println!("{}", ara294::nucleo::texto_demo(&ara294::nucleo::demo())),
        "analisar" => {
            let Some(arquivo) = args.get(1) else {
                eprintln!("uso: ara294 analisar <arquivo.json>");
                return ExitCode::from(2);
            };
            let conteudo = match std::fs::read_to_string(arquivo) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("não consegui ler {arquivo}: {e}");
                    return ExitCode::from(2);
                }
            };
            match ara294::json::analisar_json(&conteudo)
                .and_then(|v| ara294::nucleo::entrada_de_json(&v))
            {
                Ok(e) => println!("{}", ara294::nucleo::texto_demo(&ara294::nucleo::analisar(&e))),
                Err(e) => {
                    eprintln!("entrada inválida: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        "grafico" => {
            let svg = ara294::grafico::grafico_svg();
            if let Some(destino) = args.get(1) {
                if let Err(e) = std::fs::write(destino, &svg) {
                    eprintln!("não consegui escrever {destino}: {e}");
                    return ExitCode::from(2);
                }
            } else {
                print!("{svg}");
            }
        }
        "serve" => ara294::web::servir(),
        _ => println!("ARA 294 · Tradução Comunitária\nuso: ara294 <demo|analisar arquivo.json|grafico [arquivo]|serve|--version>"),
    }
    ExitCode::SUCCESS
}
