//! Extrator mínimo de números de um objeto JSON plano (sem crates).
//! Suficiente para o arquivo de exemplo e o corpo do POST.

pub fn numero(texto: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let pos = texto.find(&padrao)? + padrao.len();
    let resto = texto[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(resto.len());
    resto[..fim].parse::<f64>().ok()
}

pub fn config_de_json(texto: &str) -> Result<crate::rede::Config, String> {
    let mut cfg = crate::rede::Config::default();
    if let Some(v) = numero(texto, "neuronios") {
        cfg.neuronios = v as usize;
    }
    if let Some(v) = numero(texto, "passos") {
        cfg.passos = v as usize;
    }
    if let Some(v) = numero(texto, "limiar") {
        cfg.limiar = v;
    }
    if let Some(v) = numero(texto, "vazamento") {
        cfg.vazamento = v;
    }
    if let Some(v) = numero(texto, "peso") {
        cfg.peso = v;
    }
    if let Some(v) = numero(texto, "taxa_entrada") {
        cfg.taxa_entrada = v;
    }
    if let Some(v) = numero(texto, "seed") {
        cfg.seed = v as u64;
    }
    if let Some(v) = numero(texto, "energia_pj_spike") {
        cfg.energia_pj_spike = v;
    }
    if let Some(v) = numero(texto, "energia_pj_denso") {
        cfg.energia_pj_denso = v;
    }
    cfg.validar()?;
    Ok(cfg)
}
