## Zusammenfassung / Summary
<!-- Kurze Beschreibung der Änderungen / Brief description of the changes -->

## Änderungen / Changes
-

## Prüfungen / Checks
<!-- Zutreffendes ankreuzen / Check what you verified -->
- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] `cd shell && go test -mod=vendor -race -timeout 40s ./...`
- [ ] `node shell/startup_test.cjs` (inkl. `core-error` und `render-error`)

## Checkliste / Checklist
- [ ] Keine privaten Schlüssel, Tokens oder lokale Nutzerdaten enthalten / No private keys, tokens, or local user data included
- [ ] Dokumentation (`README.md`, `HANDBUCH.md` usw.) bei Bedarf aktualisiert / Documentation updated if applicable
- [ ] Bei geänderten Abhängigkeiten: `vendor/`, `licenses/` und `THIRD_PARTY.md` geprüft / If dependencies changed: `vendor/`, `licenses/`, and `THIRD_PARTY.md` checked
