.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2063 demo
serve: build
	./bin/ara2063 serve
grafico: build
	./bin/ara2063 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2063 grafico /tmp/ara2063-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2063-grafico-check.svg
	./bin/ara2063 demo > /dev/null
	./bin/ara2063 explain exemplo/profile.json > /dev/null
clean:
	cargo clean
