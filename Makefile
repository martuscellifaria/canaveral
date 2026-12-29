PREFIX ?= $(HOME)/.local
BINDIR  = $(PREFIX)/bin
APPDIR  = $(PREFIX)/share/applications
ICONDIR = $(PREFIX)/share/icons/hicolor/256x256/apps

build:
	cargo build --release

install: build
	install -Dm755 target/release/canaveral $(DESTDIR)$(BINDIR)/canaveral

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/canaveral

.PHONY: build install uninstall
