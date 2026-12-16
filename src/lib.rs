//! ARA 955 — Chips Neuromórficos.
//! Rede de neurônios spiking de brinquedo (integra-e-dispara), local e
//! privada, só biblioteca padrão. Simulação rotulada: não modela nenhum
//! chip real nem cérebro de verdade.

pub mod grafico;
pub mod jsonmini;
pub mod rede;
pub mod web;

pub const VERSAO: &str = "1.0.0";
pub const PORTA_PADRAO: u16 = 9550;
pub const ROTULO: &str =
    "simulação rotulada: rede spiking de brinquedo, energia por spike inventada para estudo";
