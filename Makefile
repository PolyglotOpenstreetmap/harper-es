# SPDX-License-Identifier: Apache-2.0
# After the Makefile of sk-spell/harper-sk, copyright 2026 Branislav Klocok.
#
# Rebuild the Spanish data for Harper from the RLA-ES dictionaries, which
# LibreOffice/dictionaries publishes built and per country.
#
#   make               fetch + build
#   make fetch         clone or update the source
#   make build         regenerate the data
#   make freq-classes  regenerate data/frequency/classes.tsv (after a build)
#   make check         unit tests, then hold data and plugin against hunspell
#
# To build against an existing checkout instead of cloning:
#   make build UPSTREAM=../dictionaries

SOURCE_URL   ?= https://github.com/LibreOffice/dictionaries.git
FREQ_URL     ?= https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/es/es_full.txt
UPSTREAM     ?= upstream/dictionaries
DATA         ?= data
PYTHON       ?= python3
# The OpenSubtitles frequency list (content CC BY-SA 4.0). Not committed.
FREQ_LIST    ?= es_full.txt
ACCEPTS      ?= plugin/target/release/examples/accepts

# Lazy, so that it names the checkout `make fetch` has just made.
REV = $(shell git -C $(UPSTREAM) log -1 --format='%h (%ad)' --date=short -- es 2>/dev/null || echo unknown)

.PHONY: all fetch build freq-classes test precision coverage check

all:
	$(MAKE) fetch
	$(MAKE) build

fetch:
	@if [ -d "$(UPSTREAM)/.git" ]; then \
	  echo "updating $(UPSTREAM)"; git -C "$(UPSTREAM)" pull --ff-only; \
	else \
	  echo "cloning into $(UPSTREAM)"; git clone --filter=blob:none --sparse "$(SOURCE_URL)" "$(UPSTREAM)" && \
	  git -C "$(UPSTREAM)" sparse-checkout set es; \
	fi

build:
	$(PYTHON) scripts/build_data.py $(UPSTREAM)/es -o $(DATA) --source-rev "$(REV)"
	@echo "built from LibreOffice/dictionaries $(REV)"

$(FREQ_LIST):
	curl -sSfL -o $@ "$(FREQ_URL)"

freq-classes: $(FREQ_LIST)
	$(PYTHON) scripts/freq_classes.py --dict $(DATA)/dictionary.dict \
	  --annotations $(DATA)/annotations.json --list $(FREQ_LIST) -o $(DATA)/frequency/classes.tsv

test:
	$(PYTHON) -m unittest discover -s scripts -p 'test_*.py'

precision:
	$(PYTHON) scripts/check_data.py precision --hunspell $(UPSTREAM)/es

coverage: $(FREQ_LIST)
	cd plugin && cargo build --release --example accepts
	$(PYTHON) scripts/check_data.py coverage --hunspell $(UPSTREAM)/es \
	  --words $(FREQ_LIST) --accepts $(ACCEPTS)

check: test precision coverage
