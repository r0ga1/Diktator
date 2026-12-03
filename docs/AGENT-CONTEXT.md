# Projektkontext: Diktator

Aktualisiert am 3. Dezember 2026. `origin/main` enthält PR #2, #3 und #4 (Stand `af335c3`). Die lokale Herdr-Arbeitskopie hat diesen Stand in ihren Kontextbranch übernommen; aktuelle Änderungen vor Aufgabenbeginn mit Git prüfen.

## Zweck

Lokale Windows-Diktiersoftware mit eingebettetem Parakeet-v3-Modell. Kein Cloud-Diktat als Standard, Windows x64/ARM64 als Auslieferungsziele.

## Architektur und Einstieg

- Rust-Projekt (`Cargo.toml`, Version 0.13.1) für Laufzeit/Audio/Texteingabe, Windows-spezifische Abhängigkeiten.
- `shell/`: Go-/WebView2-Dashboard und Prozesskommunikation; `installer/`: Windows-Installer.
- Rust-Abhängigkeiten unter `vendor/`, Go-Abhängigkeiten unter `shell/vendor/`; native Quellen und Modelldateien bewusst versionieren/verifizieren.
- Einstieg: `README.md`, `DEVELOPMENT.md`, `HANDBUCH.md`, `RELEASING.md`, `THIRD_PARTY.md`.

## Prüfbefehle und Plattformgrenzen

Laut `DEVELOPMENT.md`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **unter Windows**. `cd shell && go test -mod=vendor -race -timeout 40s ./...`; `node shell/startup_test.cjs` für Dashboard-Bootstrap.

Vollständiger Cross-Build benötigt Rust/Go/Python und LLVM-MinGW; Installer benötigt NSIS. Modelle/Runtime können mehrere GB benötigen: nicht bei jeder Kontextprüfung herunterladen/bauen. Echte Modelltests benötigen `DIKTATOR_TEST_ROOT`. Linux-ARM64-VPS ist kein Ersatz für Windows-Abnahmetests. README nennt ARM64-Hardwareabnahme als offen.

## Besondere Schutzregeln

Private Release-Signierschlüssel niemals ausgeben, in Git aufnehmen oder auf die VPS kopieren. Releases nur bei ausdrücklichem Veröffentlichungsauftrag nach RELEASING.md durchführen; ein solcher Auftrag ist kein pauschal verbotener Vorgang. Update-Signaturprüfung/Hashprüfung erhalten. Audio und diktierte Texte sind privat; keine echten Aufnahmen in Tests oder Agentenprompts. Lizenz- und Drittanbieterhinweise erhalten.

## Arbeitsweise und Geräteabgleich

- Zuerst `git status --short --branch`, `git log -5 --oneline` und die relevanten Projektanweisungen lesen. Der Kontext ist Orientierung; Arbeitsbaum und Konfiguration sind die Wahrheit.
- Pro Aufgabe eigener Branch und Git-Worktree; keine Änderungen direkt auf main/master. Vorhandene lokale Änderungen nicht überschreiben, kein `reset --hard`/`clean`.
- Mac, Windows und VPS haben getrennte Arbeitskopien. Nur gepushte Commits können über `git fetch` sichtbar werden. Uncommittete Dateien und ungespeicherte Editorinhalte werden nicht automatisch übertragen.
- `git fetch origin --prune` aktualisiert Remote-Referenzen; danach `git log --oneline HEAD..origin/<branch>` und Diff prüfen. In sauberem Arbeitsbaum ggf. `git pull --ff-only`; Konflikte bewusst auflösen. Zugangsdaten und private Schlüssel gehören nicht in Git.
- Kontext weiterführen: pro Aufgabe kurze Übergabe mit Ziel, Branch, Änderungen, ausgeführten Tests, offenen Punkten und nächstem Schritt. Keine Auth-Tokens, privaten Daten oder vollständigen Umgebungsvariablen protokollieren.
- Kein Produktionsdeploy, Datenbankreset, Kundenversand oder Push ohne passenden Auftrag. Erst kleine passende Tests; keine Modell-Downloads oder langen Builds nur zum Rauchtest.

## Bestätigter Release- und GitHub-Stand

- Signierte Beta 0.13.1 veröffentlicht: https://github.com/r0ga1/Diktator/releases/tag/v0.13.1. Unveränderlicher Release-Quellstand/Tag: `208301bbacb68e06232c899b0b9f9d1b48833b0f`. Spätere Main-Commits aktualisieren Prüfabläufe und Download-Dokumentation.
- Windows-x64-Neuinstallation, echtes Dashboard, deutsche lokale Parakeet-Erkennung, Tastaturerfassung und Modellfreigabe bestanden: https://github.com/r0ga1/Diktator/actions/runs/47082582139.
- Echter öffentlicher Updateweg von unverändertem 0.13.0 nach 0.13.1 einschließlich WinHTTP-Download, CNG-Signaturprüfung, Installer/Helfer und Datenerhalt bestanden: https://github.com/r0ga1/Diktator/actions/runs/47130816805. ARM64 wurde gebaut, aber nicht auf echter ARM-Hardware abgenommen.
- Installer verwenden ein zusammenpassendes NSIS-3.13-SDK mit geprüften Hashes (`installer/nsis-toolchain.json`). Compiler und Stubs nicht aus unterschiedlichen SDKs mischen; das verursachte einen vor Veröffentlichung behobenen Installerabsturz.
- Die Veröffentlichung und PR-Merges erfolgten über den bestehenden GitHub-Login auf dem Mac. Auf der VPS ist inzwischen die private GitHub-App Herdr Roan Workspace für alle eigenen aktuellen/zukünftigen Repositories aktiv. Root-seitige Token-Erneuerung sowie echte private Repo-Anlage, Push, PR-Merge und Release-Upload wurden geprüft. `herdr-github status` und `~/workspace/GITHUB.md` zeigen den aktuellen Stand. Alte Aussagen über fehlende API-Rechte sind überholt; den privaten Diktator-Signierschlüssel weiterhin auf dem Mac belassen.
- Für neue Aufgaben einen neuen Branch vom aktualisierten `origin/main` verwenden. Der Kontextbranch ist kein automatisch aktualisiertes Produktivbranch. Gepushte Änderungen mit `git fetch` auf anderen Geräten holen; uncommittete Dateien werden nicht übertragen.
