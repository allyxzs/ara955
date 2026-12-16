use ara955::grafico::grafico_svg;
use ara955::jsonmini::config_de_json;
use ara955::rede::{demo, simular, Config, Resultado};
use ara955::web::servir;
use ara955::{PORTA_PADRAO, ROTULO, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "ARA 955 — Chips Neuromórficos (simulação rotulada)
uso:
  ara955 demo                     rede spiking determinística offline
  ara955 simular <arquivo.json>   simula a configuração do arquivo
  ara955 grafico [saida.svg]      raster SVG (padrão: assets/grafico.svg)
  ara955 serve [--porta N]        página local em 127.0.0.1:9550
  ara955 --version";

fn imprimir(cfg: &Config, r: &Resultado) {
    println!("ARA 955 — Chips Neuromórficos · {ROTULO}");
    println!(
        "rede: {} neurônios integra-e-dispara · {} passos de 1 ms · limiar {} · taxa de entrada {}",
        cfg.neuronios, cfg.passos, cfg.limiar, cfg.taxa_entrada
    );
    println!("spikes de entrada: {}", r.spikes_entrada);
    println!(
        "spikes disparados: {} ({} de {} neurônios ativos, {:.1} Hz em média)",
        r.spikes_total, r.neuronios_ativos, cfg.neuronios, r.taxa_media_hz
    );
    println!(
        "energia spiking simulada: {:.2} nJ ({} pJ/spike)",
        r.energia_spiking_nj, cfg.energia_pj_spike
    );
    println!(
        "energia densa comparada: {:.0} nJ ({} pJ por neurônio-passo)",
        r.energia_denso_nj, cfg.energia_pj_denso
    );
    println!("economia simulada: {:.1}% — silêncio custa quase nada", r.economia_pct);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "" | "-h" | "--help" | "ajuda" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "--version" => {
            println!("ara955 {VERSAO}");
            ExitCode::SUCCESS
        }
        "demo" => {
            imprimir(&Config::default(), &demo());
            ExitCode::SUCCESS
        }
        "simular" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara955 simular <arquivo.json>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|t| config_de_json(&t))
                .and_then(|cfg| simular(&cfg).map(|r| (cfg, r)))
            {
                Ok((cfg, r)) => {
                    imprimir(&cfg, &r);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => {
                    println!("grafico escrito em {destino}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let mut porta = PORTA_PADRAO;
            if let Some(pos) = args.iter().position(|a| a == "--porta") {
                if let Some(v) = args.get(pos + 1).and_then(|s| s.parse().ok()) {
                    porta = v;
                }
            }
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n{AJUDA}");
            ExitCode::from(2)
        }
    }
}
