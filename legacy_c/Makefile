.PHONY: all bench debug run

all:
	mkdir -p bin && gcc -Wall -O2 ./src/*.c -o ./bin/main -Iinclude -lm

bench:
	mkdir -p bin && gcc -O3 -march=native -DNDEBUG ./src/*.c -o ./bin/main_bench -Iinclude -lm

debug:
	mkdir -p bin && gcc -Wall -g3 ./src/*.c -o ./bin/main -Iinclude -lm

run:
	./bin/main
