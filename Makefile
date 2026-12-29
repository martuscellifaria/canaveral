PREFIX ?= $(HOME)/.local
BINDIR  = $(PREFIX)/bin
APPDIR  = $(PREFIX)/share/applications
ICONDIR = $(PREFIX)/share/icons/hicolor/256x256/apps

install: target/release/canaveral
	install -Dm755 target/release/canaveral $(DESTDIR)$(BINDIR)/canaveral
	# install -Dm644 assets/canaveral.desktop $(DESTDIR)$(APPDIR)/canaveral.desktop
	# install -Dm644 assets/canaveral.png $(DESTDIR)$(ICONDIR)/canaveral.png
	# -update-desktop-database $(DESTDIR)$(APPDIR) 2>/dev/null
	# -gtk-update-icon-cache -qtf $(DESTDIR)$(PREFIX)/share/icons/hicolor 2>/dev/null

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/canaveral
	# rm -f $(DESTDIR)$(APPDIR)/canaveral.desktop
	# rm -f $(DESTDIR)$(ICONDIR)/canaveral.png

.PHONY: install uninstall
