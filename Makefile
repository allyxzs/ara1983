.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1983 demo
grafico:
	./bin/ara1983 grafico assets/grafico.svg
serve:
	./bin/ara1983 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1983 grafico /tmp/ara1983-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1983-grafico-check.svg
	./bin/ara1983 demo > /dev/null
	./bin/ara1983 texture exemplo/texture.json > /dev/null
clean:
	cargo clean
