CC = clang
CFLAGS = -std=c23 -Werror -Wall
BUILD = build
FILE = main

.PHONY: build run clean

build: $(BUILD)/$(FILE)

run: build
	./$(BUILD)/$(FILE) $(ARGS)

$(BUILD)/%: %.c
	mkdir -p $(BUILD)
	$(CC) $(CFLAGS) $< -o $@

clean:
	rm -rf $(BUILD)

