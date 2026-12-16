//! Gráfico SVG determinístico: raster de spikes + energia comparada.
use crate::rede::{demo, Config};

pub fn grafico_svg() -> String {
    let cfg = Config::default();
    let r = demo();
    let (larg, alt) = (880.0, 480.0);
    let (mx, my, area_h) = (70.0, 56.0, 300.0);
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{larg}\" height=\"{alt}\" viewBox=\"0 0 {larg} {alt}\">\n"
    ));
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#050914\"/>\n");
    s.push_str("<text x=\"70\" y=\"34\" font-family=\"monospace\" font-size=\"17\" fill=\"#cfe6ff\">ARA 955 — raster de spikes (rede de brinquedo, 64 neurônios × 200 ms)</text>\n");
    for (passo, neuronio) in &r.raster {
        let x = mx + (*passo as f64 / cfg.passos as f64) * (larg - mx - 30.0);
        let y = my + (*neuronio as f64 / cfg.neuronios as f64) * area_h;
        s.push_str(&format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"2.4\" fill=\"#ffd76a\" opacity=\"0.9\"/>\n"
        ));
    }
    s.push_str(&format!(
        "<text x=\"{mx}\" y=\"{}\" font-family=\"monospace\" font-size=\"11\" fill=\"#7d93b8\">tempo simulado → (cada ponto é um spike; linha = neurônio)</text>\n",
        my + area_h + 22.0
    ));
    // barras de energia (escala log visual via raiz quadrada)
    let base = alt - 56.0;
    let escala = |nj: f64| (nj.sqrt() / r.energia_denso_nj.sqrt()) * 78.0;
    let h1 = escala(r.energia_spiking_nj).max(2.0);
    let h2 = escala(r.energia_denso_nj);
    s.push_str(&format!(
        "<rect x=\"120\" y=\"{:.1}\" width=\"150\" height=\"{h1:.1}\" fill=\"#ffd76a\"/>\n",
        base - h1
    ));
    s.push_str(&format!(
        "<rect x=\"340\" y=\"{:.1}\" width=\"150\" height=\"{h2:.1}\" fill=\"#3a5a8c\"/>\n",
        base - h2
    ));
    s.push_str(&format!(
        "<text x=\"120\" y=\"{}\" font-family=\"monospace\" font-size=\"12\" fill=\"#ffd76a\">spiking: {:.2} nJ</text>\n",
        base + 20.0, r.energia_spiking_nj
    ));
    s.push_str(&format!(
        "<text x=\"340\" y=\"{}\" font-family=\"monospace\" font-size=\"12\" fill=\"#9db9dd\">denso: {:.0} nJ (economia simulada de {:.1}%)</text>\n",
        base + 20.0, r.energia_denso_nj, r.economia_pct
    ));
    s.push_str("<text x=\"560\" y=\"452\" font-family=\"monospace\" font-size=\"10\" fill=\"#5b7194\">simulação rotulada — energia inventada</text>\n</svg>\n");
    s
}
