# Entwickeln und Releases bauen

Getesteter Cross-Build: macOS, Rust 1.99.1, Go 1.26.1, Python 3.12+, LLVM-MinGW
20261020. Abhängigkeiten liegen unter `vendor/` und `shell/vendor/`.

```sh
rustup target add x86_64-pc-windows-gnullvm aarch64-pc-windows-gnullvm
python3 tools/fetch_native_sources.py
python3 build.py --cache /path/to/cache --out /path/to/dist --toolchain /path/to/llvm-mingw --layout-only
python3 installer/build_installer.py --cache /path/to/cache --out /path/to/dist
```

NSIS wird auf dem Buildsystem benötigt; alternativ unterstützt der zweite Schritt
`--docker-container NAME` mit einem Linux-Container und `/workspace`-Einbindung.
Das Packaging verlangt NSIS 3.13 (Standardkonfiguration, `NSIS_MAX_STRLEN=1024`,
ohne `NSIS_CONFIG_LOG`) und die offiziellen x86-Unicode-Stubs/Plugins. Version,
SDK-Download/SHA-256 und die Hashes der verwendbaren Stub-/Plugin-Dateien stehen
in `installer/nsis-toolchain.json`; das Buildskript prüft diese vor dem Packaging.
Homebrew `makensis` 3.13 enthält diesen offiziellen SDK. Ein früher gesetztes
`NSISDIR` muss auf diesen SDK zeigen oder entfernt werden.

Beide Setups verwenden einen x86-Unicode-Wrapper. Die enthaltene App bleibt nativ
x64 beziehungsweise ARM64; `${IsNativeAMD64}`/`${IsNativeARM64}` verhindern den
falschen Download, `SetRegView 64` bleibt aktiv. Der ARM64-Installer verwendete
bereits zuvor einen x86-Wrapper. Für den bisherigen amd64-Wrapper war kein
funktionaler Bedarf dokumentiert. Ein x86-Setup läuft auf beiden unterstützten
Windows-Architekturen und kann unverändert die nativen App-Dateien installieren.

Compiler, Stub und Plugins dürfen nicht aus unterschiedlich konfigurierten
Distributionen gemischt werden: [MSYS2 NSIS 3.13-2](https://github.com/msys2/MINGW-packages/blob/master/mingw-w64-nsis/PKGBUILD) verwendet `NSIS_MAX_STRLEN=8192`
und `NSIS_CONFIG_LOG=yes`, der offizielle SDK 1024 ohne Logging-Instruktionen.
Dieser Mix erzeugte einen Setup-Absturz vor `.onInit` (`0xC0000005`), unabhängig
vom App-Payload. Der native Windows-[A/B-Test](https://github.com/r0ga1/Diktator/actions/runs/47080682605)
reproduziert den Absturz schon mit einer winzigen Basic-EXE; beide offiziellen
x86-Proben einschließlich Windows-/Architekturerkennung liefen erfolgreich.
Das ersetzt nicht die anschließende vollständige Candidate-Installer-Abnahme.

Build-Downloads sind mit Version und SHA-256 fixiert. `bsdtar` entpackt die
Microsoft-CABs. Fixed Runtime 156.0.4314.42 wird als App-Dateien mitgeliefert und
muss durch neue, geprüfte App-Releases gepflegt werden.

Prüfungen: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test` unter Windows; für echte Modelltests zusätzlich `DIKTATOR_TEST_ROOT`
setzen. `cd shell && go test -mod=vendor -race -timeout 40s ./...` und
`node shell/startup_test.cjs` prüfen Pipe-Verhalten und Dashboard-Bootstrap.
Der Speech-Vergleich liegt unter `tools/evaluate_speech.py` und `tests/quality/`;
der ausgewählte kleine Testsatz ist kein unabhängiger Produktvergleich.

Releases signiert der Maintainer lokal mit `tools/publish_release.py`; Ablauf und
Schlüsselverwaltung stehen in [RELEASING.md](RELEASING.md). Der private Schlüssel
gehört niemals ins Repository, Quellpaket oder App-Paket. Forks benötigen eine
eigene Updatequelle und einen eigenen Schlüssel.
