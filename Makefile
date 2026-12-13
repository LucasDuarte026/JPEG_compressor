CARGO := /home/luska/.cargo/bin/cargo

.PHONY: all build-c build-rust test bench-micro dataset-100 bench-100

all: build-c build-rust

build-c:
	$(MAKE) -C legacy_c all
	$(MAKE) -C legacy_c bench

build-rust:
	$(CARGO) build --manifest-path rust_compressor/Cargo.toml --release

test:
	$(CARGO) test --manifest-path rust_compressor/Cargo.toml

bench-micro:
	$(CARGO) bench --manifest-path rust_compressor/Cargo.toml

dataset-100:
	python3 benchmarks/generate_dataset_100.py

bench-100: build-c build-rust
	python3 benchmarks/run_benchmark_100.py
