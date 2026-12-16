use ara955::grafico::grafico_svg;
use ara955::jsonmini::{config_de_json, numero};
use ara955::rede::{demo, resultado_json, simular, Config};
use ara955::web::responder;

#[test]
fn demo_deterministica_e_ativa() {
    let a = demo();
    let b = demo();
    assert_eq!(a, b);
    assert!(a.spikes_total > 0, "a rede da demo precisa disparar");
    assert!(a.neuronios_ativos > 32);
    assert!(a.taxa_media_hz > 0.0);
}

#[test]
fn energia_spiking_menor_que_densa() {
    let r = demo();
    assert!(r.energia_spiking_nj < r.energia_denso_nj);
    assert!(r.economia_pct > 90.0, "economia foi {}", r.economia_pct);
    // conferência manual: spikes x 25 pJ
    let esperado = r.spikes_total as f64 * 25.0 / 1000.0;
    assert!((r.energia_spiking_nj - esperado).abs() < 1e-9);
}

#[test]
fn limiar_altissimo_silencia_a_rede() {
    let cfg = Config { limiar: 1000.0, ..Config::default() };
    let r = simular(&cfg).unwrap();
    assert_eq!(r.spikes_total, 0);
    assert_eq!(r.energia_spiking_nj, 0.0);
}

#[test]
fn sem_entrada_sem_spikes() {
    let cfg = Config { taxa_entrada: 0.0, ..Config::default() };
    let r = simular(&cfg).unwrap();
    assert_eq!(r.spikes_entrada, 0);
    assert_eq!(r.spikes_total, 0);
}

#[test]
fn mais_entrada_mais_spikes() {
    let pouca = simular(&Config { taxa_entrada: 0.02, ..Config::default() }).unwrap();
    let muita = simular(&Config { taxa_entrada: 0.30, ..Config::default() }).unwrap();
    assert!(muita.spikes_total > pouca.spikes_total);
}

#[test]
fn seed_muda_o_trem_mas_reproduz() {
    let a = simular(&Config { seed: 1, ..Config::default() }).unwrap();
    let b = simular(&Config { seed: 2, ..Config::default() }).unwrap();
    let a2 = simular(&Config { seed: 1, ..Config::default() }).unwrap();
    assert_eq!(a.raster, a2.raster);
    assert_ne!(a.raster, b.raster);
}

#[test]
fn config_invalida_e_rejeitada() {
    assert!(simular(&Config { neuronios: 1, ..Config::default() }).is_err());
    assert!(simular(&Config { vazamento: 1.5, ..Config::default() }).is_err());
    assert!(simular(&Config { taxa_entrada: 2.0, ..Config::default() }).is_err());
}

#[test]
fn jsonmini_le_numeros() {
    let texto = "{\"neuronios\": 128, \"taxa_entrada\": 0.12, \"seed\": 42}";
    assert_eq!(numero(texto, "neuronios"), Some(128.0));
    assert_eq!(numero(texto, "taxa_entrada"), Some(0.12));
    assert_eq!(numero(texto, "ausente"), None);
    let cfg = config_de_json(texto).unwrap();
    assert_eq!(cfg.neuronios, 128);
    assert_eq!(cfg.seed, 42);
}

#[test]
fn grafico_deterministico_com_raster() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("raster de spikes"));
    assert!(grafico_svg().contains("<circle"));
}

#[test]
fn json_da_demo_rotulado() {
    let j = resultado_json(&Config::default(), &demo());
    assert!(j.contains("\"agente\":\"ara955\""));
    assert!(j.contains("simulação rotulada"));
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let (status, _, corpo) = responder("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"porta\":9550"));
    let (status, _, corpo) = responder("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("spikes_total"));
    let (status, _, corpo) = responder("GET", "/", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("Chips Neuromórficos"));
    assert!(corpo.contains("SIMULAÇÃO ROTULADA"));
    let (status, _, corpo) = responder("POST", "/api/simular", "{\"neuronios\":16,\"passos\":50}");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"neuronios\":16"));
    let (status, _, _) = responder("POST", "/api/simular", "{\"neuronios\":1}");
    assert_eq!(status, 400);
    let (status, _, _) = responder("GET", "/nada", "");
    assert_eq!(status, 404);
}
