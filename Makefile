.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara119 demo

serve: build
	./bin/ara119 serve

grafico: build
	./bin/ara119 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara119 grafico /tmp/grafico-119.svg
	diff assets/grafico.svg /tmp/grafico-119.svg
	./bin/ara119 demo > /dev/null
	./bin/ara119 escala exemplo/design.json > /dev/null

clean:
	cargo clean
