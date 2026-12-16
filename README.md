<p align="center">
  <img src="assets/demo.gif" width="820" alt="Rede de sinapses luminosas sobre fundo escuro, com pulsos dourados viajando entre neurônios">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Sinapses luminosas ligadas por filamentos azuis no escuro">
</p>

<h1 align="center">ARA 955 — Chips Neuromórficos</h1>

<p align="center"><em>Processadores que imitam o cérebro e gastam quase nada — silêncio custa quase nada.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Rede de 64 neurônios luminosos com pulsos viajando pelas sinapses">
</p>

> **Simulação rotulada:** a rede é um **brinquedo** (neurônios
> integra-e-dispara simplificados em anel) e a energia por spike é
> **inventada para estudo**. Não modela nenhum chip real (Loihi, TrueNorth
> e afins têm arquiteturas próprias) nem um cérebro de verdade — serve
> para sentir a ideia central: **computar por eventos**, não por relógio.

## O que faz

Cada neurônio acumula potencial, **vaza** com o tempo (decay), dispara um
**spike** ao cruzar o limiar e entra em período refratário. Spikes de
entrada chegam por um trem pseudoaleatório determinístico (seed fixa) e
os disparos propagam ao vizinho do anel. O ARA 955 mede:

- spikes disparados, neurônios ativos e **taxa média (Hz)**;
- **energia spiking simulada** — só quem dispara paga (pJ por spike);
- **energia densa comparada** — um processador comum cobrando por
  neurônio a cada passo, disparando ou não;
- a **economia simulada** entre os dois mundos.

## Demo (determinística, offline)

```console
$ ./bin/ara955 demo
ARA 955 — Chips Neuromórficos · simulação rotulada: rede spiking de brinquedo, energia por spike inventada para estudo
rede: 64 neurônios integra-e-dispara · 200 passos de 1 ms · limiar 1 · taxa de entrada 0.1
spikes de entrada: 1216
spikes disparados: 311 (64 de 64 neurônios ativos, 24.3 Hz em média)
energia spiking simulada: 7.78 nJ (25 pJ/spike)
energia densa comparada: 1280 nJ (100 pJ por neurônio-passo)
economia simulada: 99.4% — silêncio custa quase nada
```

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Raster de spikes da demo e barras de energia spiking contra densa">
</p>

## Como rodar

Requer Rust (cargo) — **sem crates externas**, só a biblioteca padrão.

```bash
./bin/ara955 demo                        # rede determinística da demo
./bin/ara955 simular exemplo/rede.json   # sua configuração (JSON)
./bin/ara955 grafico assets/grafico.svg  # raster SVG gerado pelo código
./bin/ara955 serve                       # página local (sinapses luminosas)
make test                                # testes
make check                               # testes + gráfico byte a byte + exemplo
```

A página abre em **http://127.0.0.1:9550** — sinapses douradas pulsando
sobre o escuro; ajuste neurônios, taxa de entrada, limiar e passos e veja
a rede responder.

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara955", "porta": 9550, ...}` |
| `GET /api/demo` | a simulação da demo em JSON (com raster) |
| `POST /api/simular` | corpo `{"neuronios": 64, "passos": 200, "limiar": 1, "taxa_entrada": 0.1, ...}` |

## Testes

11 testes de integração (`cargo test`) cobrem determinismo, energia
spiking menor que a densa (com conferência manual), limiar altíssimo
silenciando a rede, ausência de entrada, efeito da taxa, seed que muda e
reproduz o trem, validação, leitura do JSON, gráfico determinístico e o
servidor (health/demo/POST/página/404).

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:9550`, sem rede
externa, sem CDN, sem telemetria. Nenhum dado sai da sua máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Família ARA 9xx · Inteligência & Pesquisa.
