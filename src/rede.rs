//! Núcleo: neurônios integra-e-dispara com vazamento (LIF) em anel.
//!
//! Cada passo vale 1 ms simulado. Um neurônio acumula potencial, vaza
//! (decay), dispara um spike ao cruzar o limiar e entra em refratário.
//! A entrada externa é um trem de spikes pseudoaleatório determinístico
//! (LCG com seed fixa). Energia: cada spike custa pJ simulados; o
//! comparativo "denso" cobra o mesmo custo por neurônio a cada passo,
//! como um processador comum que calcula tudo sempre. Rotulado: os
//! valores de energia são inventados, só a ordem de grandeza ensina.

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub neuronios: usize,
    pub passos: usize,
    pub limiar: f64,
    pub vazamento: f64, // fator de decay por passo (0..1)
    pub peso: f64,      // salto de potencial por spike de entrada/vizinho
    pub taxa_entrada: f64, // probabilidade de spike externo por passo
    pub seed: u64,
    pub energia_pj_spike: f64,
    pub energia_pj_denso: f64, // por neurônio-passo no comparativo denso
}

impl Default for Config {
    fn default() -> Self {
        Config {
            neuronios: 64,
            passos: 200,
            limiar: 1.0,
            vazamento: 0.85,
            peso: 0.6,
            taxa_entrada: 0.10,
            seed: 955,
            energia_pj_spike: 25.0,
            energia_pj_denso: 100.0,
        }
    }
}

impl Config {
    pub fn validar(&self) -> Result<(), String> {
        if !(2..=4096).contains(&self.neuronios) {
            return Err("neuronios precisa estar entre 2 e 4096".into());
        }
        if !(1..=100_000).contains(&self.passos) {
            return Err("passos precisa estar entre 1 e 100000".into());
        }
        if self.limiar <= 0.0 || !self.limiar.is_finite() {
            return Err("limiar precisa ser > 0".into());
        }
        if !(0.0..1.0).contains(&self.vazamento) {
            return Err("vazamento precisa estar em [0,1)".into());
        }
        if self.peso <= 0.0 || !self.peso.is_finite() {
            return Err("peso precisa ser > 0".into());
        }
        if !(0.0..=1.0).contains(&self.taxa_entrada) {
            return Err("taxa_entrada precisa estar em [0,1]".into());
        }
        if self.energia_pj_spike <= 0.0 || self.energia_pj_denso <= 0.0 {
            return Err("energias precisam ser > 0".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resultado {
    pub spikes_total: usize,
    pub spikes_entrada: usize,
    pub spikes_por_neuronio: Vec<usize>,
    pub raster: Vec<(usize, usize)>, // (passo, neurônio), teto de 4000
    pub taxa_media_hz: f64,
    pub neuronios_ativos: usize,
    pub energia_spiking_nj: f64,
    pub energia_denso_nj: f64,
    pub economia_pct: f64,
}

/// LCG determinístico (Numerical Recipes) — mesma seed, mesmo trem.
struct Lcg(u64);
impl Lcg {
    fn proximo(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64) / ((1u64 << 31) as f64)
    }
}

pub fn simular(cfg: &Config) -> Result<Resultado, String> {
    cfg.validar()?;
    let n = cfg.neuronios;
    let mut potencial = vec![0.0f64; n];
    let mut refratario = vec![0usize; n];
    let mut por_neuronio = vec![0usize; n];
    let mut raster = Vec::new();
    let mut spikes_entrada = 0usize;
    let mut rng = Lcg(cfg.seed ^ 0x9e3779b97f4a7c15);
    // spikes do passo anterior propagam ao vizinho seguinte do anel
    let mut anteriores = vec![false; n];
    for passo in 0..cfg.passos {
        let mut disparou = vec![false; n];
        for i in 0..n {
            if refratario[i] > 0 {
                refratario[i] -= 1;
                potencial[i] = 0.0;
                continue;
            }
            potencial[i] *= cfg.vazamento;
            if rng.proximo() < cfg.taxa_entrada {
                potencial[i] += cfg.peso;
                spikes_entrada += 1;
            }
            if anteriores[(i + n - 1) % n] {
                potencial[i] += cfg.peso * 0.7;
            }
            if potencial[i] >= cfg.limiar {
                disparou[i] = true;
                por_neuronio[i] += 1;
                if raster.len() < 4000 {
                    raster.push((passo, i));
                }
                potencial[i] = 0.0;
                refratario[i] = 2;
            }
        }
        anteriores = disparou;
    }
    let spikes_total: usize = por_neuronio.iter().sum();
    let segundos = cfg.passos as f64 / 1000.0;
    let energia_spiking_nj = spikes_total as f64 * cfg.energia_pj_spike / 1000.0;
    let energia_denso_nj = (n * cfg.passos) as f64 * cfg.energia_pj_denso / 1000.0;
    Ok(Resultado {
        spikes_total,
        spikes_entrada,
        neuronios_ativos: por_neuronio.iter().filter(|&&c| c > 0).count(),
        spikes_por_neuronio: por_neuronio,
        raster,
        taxa_media_hz: if segundos > 0.0 {
            spikes_total as f64 / n as f64 / segundos
        } else {
            0.0
        },
        energia_spiking_nj,
        energia_denso_nj,
        economia_pct: if energia_denso_nj > 0.0 {
            100.0 * (1.0 - energia_spiking_nj / energia_denso_nj)
        } else {
            0.0
        },
    })
}

pub fn demo() -> Resultado {
    simular(&Config::default()).expect("config da demo é válida")
}

pub fn resultado_json(cfg: &Config, r: &Resultado) -> String {
    let raster: Vec<String> = r
        .raster
        .iter()
        .take(600)
        .map(|(p, i)| format!("[{p},{i}]"))
        .collect();
    format!(
        "{{\"agente\":\"ara955\",\"nome\":\"Chips Neuromórficos\",\"rotulo\":\"{}\",\
         \"neuronios\":{},\"passos\":{},\"limiar\":{},\"taxa_entrada\":{},\
         \"spikes_total\":{},\"spikes_entrada\":{},\"neuronios_ativos\":{},\
         \"taxa_media_hz\":{:.2},\"energia_spiking_nj\":{:.3},\
         \"energia_denso_nj\":{:.1},\"economia_pct\":{:.2},\"raster\":[{}]}}",
        crate::ROTULO,
        cfg.neuronios,
        cfg.passos,
        cfg.limiar,
        cfg.taxa_entrada,
        r.spikes_total,
        r.spikes_entrada,
        r.neuronios_ativos,
        r.taxa_media_hz,
        r.energia_spiking_nj,
        r.energia_denso_nj,
        r.economia_pct,
        raster.join(",")
    )
}
