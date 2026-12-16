# ARA 955 — Chips Neuromórficos
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara955 demo

grafico: build
	./bin/ara955 grafico assets/grafico.svg

serve: build
	./bin/ara955 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara955 grafico /tmp/ara955-grafico-check.svg
	diff assets/grafico.svg /tmp/ara955-grafico-check.svg
	./bin/ara955 demo > /dev/null
	./bin/ara955 simular exemplo/rede.json > /dev/null

clean:
	cargo clean
