.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara294 demo

grafico: build
	./bin/ara294 grafico assets/grafico.svg

serve: build
	./bin/ara294 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara294 grafico /tmp/ara294-grafico-check.svg
	diff assets/grafico.svg /tmp/ara294-grafico-check.svg
	./bin/ara294 demo > /dev/null
	./bin/ara294 analisar exemplo/traducao.json > /dev/null

clean:
	cargo clean
