# Projektkontext: Diktator

Ermittelt am 2. Dezember 2026 aus lokaler Arbeitskopie `Diktator` bei Commit `49892b3`. Keine Testausführung, keine Produktivzugriffe.

## Zweck

Lokale Windows-Diktiersoftware mit eingebettetem Parakeet-v3-Modell. Kein Cloud-Diktat als Standard, Windows x64/ARM64 als Auslieferungsziele.

## Architektur und Einstieg

- Rust-Projekt (`Cargo.toml`, Version 0.13.0) für Laufzeit/Audio/Texteingabe, Windows-spezifische Abhängigkeiten.
- `shell/`: Go-/WebView2-Dashboard und Prozesskommunikation; `installer/`: Windows-Installer.
- Rust-Abhängigkeiten unter `vendor/`, Go-Abhängigkeiten unter `shell/vendor/`; native Quellen und Modelldateien bewusst versionieren/verifizieren.
- Einstieg: `README.md`, `DEVELOPMENT.md`, `HANDBUCH.md`, `RELEASING.md`, `THIRD_PARTY.md`.

## Prüfbefehle und Plattformgrenzen

Laut `DEVELOPMENT.md`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **unter Windows**. `cd shell && go test -mod=vendor -race -timeout 40s ./...`; `node shell/startup_test.cjs` für Dashboard-Bootstrap.

Vollständiger Cross-Build benötigt Rust/Go/Python und LLVM-MinGW; Installer benötigt NSIS. Modelle/Runtime können mehrere GB benötigen: nicht bei jeder Kontextprüfung herunterladen/bauen. Echte Modelltests benötigen `DIKTATOR_TEST_ROOT`. Linux-ARM64-VPS ist kein Ersatz für Windows-Abnahmetests. README nennt ARM64-Hardwareabnahme als offen.

## Besondere Schutzregeln

Keine privaten Release-Signierschlüssel lesen/kopieren oder automatische Releases publizieren. Update-Signaturprüfung/Hashprüfung erhalten. Audio und diktierte Texte sind privat; keine echten Aufnahmen in Tests oder Agentenprompts. Lizenz- und Drittanbieterhinweise erhalten.

## Arbeitsweise und Geräteabgleich

- Zuerst `git status --short --branch`, `git log -5 --oneline` und die relevanten Projektanweisungen lesen. Der Kontext ist Orientierung; Arbeitsbaum und Konfiguration sind die Wahrheit.
- Pro Aufgabe eigener Branch und Git-Worktree; keine Änderungen direkt auf main/master. Vorhandene lokale Änderungen nicht überschreiben, kein `reset --hard`/`clean`.
- Mac, Windows und VPS haben getrennte Arbeitskopien. Nur gepushte Commits können über `git fetch` sichtbar werden. Uncommittete Dateien und ungespeicherte Editorinhalte werden nicht automatisch übertragen.
- `git fetch origin --prune` aktualisiert Remote-Referenzen; danach `git log --oneline HEAD..origin/<branch>` und Diff prüfen. In sauberem Arbeitsbaum ggf. `git pull --ff-only`; Konflikte bewusst auflösen. Zugangsdaten und private Schlüssel gehören nicht in Git.
- Kontext weiterführen: pro Aufgabe kurze Übergabe mit Ziel, Branch, Änderungen, ausgeführten Tests, offenen Punkten und nächstem Schritt. Keine Auth-Tokens, privaten Daten oder vollständigen Umgebungsvariablen protokollieren.
- Kein Produktionsdeploy, Datenbankreset, Kundenversand oder Push ohne passenden Auftrag. Erst kleine passende Tests; keine Modell-Downloads oder langen Builds nur zum Rauchtest.
