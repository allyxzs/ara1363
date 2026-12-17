.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1363 demo
serve: build
	./bin/ara1363 serve
grafico: build
	./bin/ara1363 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1363 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara1363 demo > /dev/null
	./bin/ara1363 explore exemplo/ingredientes.json > /dev/null
clean:
	cargo clean
