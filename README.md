# Diktator

[![Windows CI](https://github.com/r0ga1/Diktator/actions/workflows/windows.yml/badge.svg)](https://github.com/r0ga1/Diktator/actions/workflows/windows.yml)
[![Release v0.13.1 Beta](https://img.shields.io/badge/Release-v0.13.1%20Beta-blue)](https://github.com/r0ga1/Diktator/releases/tag/v0.13.1)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-green)](LICENSE)

Sprechen statt tippen. Lokales Diktieren für Windows mit Parakeet v3.  
Kein Konto, keine Cloud-Spracherkennung, keine nachträgliche LLM-Umschreibung.

## Highlights

- **100 % lokal auf Windows:** Eingebettetes Parakeet-v3-Modell (25 Sprachen mit automatischer Erkennung) und Silero-Sprachfilter.
- **Flexible Texteingabe:** Live-Eingabe (pausiert bei kurzem Fensterwechsel und setzt bei Rückkehr ins Zielfenster automatisch fort), Einfügen beim Stoppen in das aktive externe Zieltextfeld oder nur Zwischenablage.
- **Natives Dashboard:** Verlauf mit Kopieren, eigenes Wörterbuch, Datei-Transkription (WAV, MP3, M4A, FLAC, Ogg/Vorbis) und Mikrofon-Pegeltest ohne Verlauf.
- **Sofort startklar:** Modell und WebView2-Laufzeit sind vollständig im Setup enthalten – keine Zusatzinstallationen nötig.

## Herunterladen

| Dein Windows-PC | Installer · 0.13.1 Beta | Hinweise |
| :--- | :--- | :--- |
| **Intel / AMD** · die meisten PCs | **[Windows x64 herunterladen →](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Setup-x64.exe)** | Auf Windows-CI geprüft |
| **ARM** · z. B. Snapdragon | [Windows ARM64 herunterladen →](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Setup-ARM64.exe) | Noch nicht auf ARM-Hardware getestet |

1. **Eine passende Setup-EXE herunterladen und öffnen.** Kein ZIP entpacken.
2. Im Assistenten Bedingungen prüfen und **Installieren** wählen (Standardordner im Benutzerprofil, keine Admin-Rechte nötig).
3. Danach **Diktator über das Startmenü öffnen**. Die Setup-Datei wird nach der Installation nicht mehr benötigt.

> **Systembedarf:** Windows 10/11 · etwa 3 GB freier Speicher · Modell und WebView2-Laufzeit sind bereits enthalten.

## Schnellstart

1. Gewünschtes Textfeld anklicken und **Strg + Alt + Leertaste** drücken.
2. Sprechen – im Standardmodus erscheint der Text bereits live im Zieltextfeld.
3. Mit demselben Kürzel stoppen, um die abschließende Erkennung einzusetzen.

Tastenkürzel (inkl. linker/rechter Zusatztasten), Ausgabemodus (**Live**, **Einfügen**, **Nur Zwischenablage**), das kleine Aufnahmefenster, Signaltöne und das Schließen in den Infobereich lassen sich im Dashboard unter **Einstellungen** anpassen.

## Automatische Updates

Automatische Updates sind standardmäßig aktiviert und fest an das Repository `r0ga1/Diktator` (Betakanal) gebunden. Jedes Update wird über eine **RSA-PSS-signierte `update.json`**, Dateigröße, SHA-256-Prüfsumme und das zugehörige Quellpaket verifiziert – unsignierte Pakete werden abgelehnt.

Geprüfte Updates lassen sich direkt über die Schaltfläche installieren und neu starten oder automatisch beim **vollständigen Beenden** (nicht beim bloßen Schließen in den Infobereich) anwenden. Abschaltbar unter **Einstellungen → App & Updates**.

> **Beta-Hinweis & Prüfstand:** Die Setup-Dateien besitzen keine Authenticode-Signatur; Windows SmartScreen kann daher vor einem unbekannten Herausgeber warnen. Installation, Dashboard, lokale deutsche Parakeet-Erkennung und Tastaturtests des neuen x64-Installers sind auf einem frischen Windows-Runner geprüft ([Prüfbericht 0.13.1](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Pruefbericht.md)). Der öffentliche Auto-Updateweg von 0.13.0 auf 0.13.1 ist einschließlich Signatur und Datenerhalt geprüft ([Update-Prüfung](https://github.com/r0ga1/Diktator/actions/runs/47130816805)). ARM64 ist noch nicht auf realer ARM-Hardware getestet.

## Dokumentation

- [Installation & Hilfe](INSTALLATION.md)
- [Handbuch](HANDBUCH.md)
- [Datenschutz](PRIVACY.md)
- [Sicherheitsmodell](SECURITY.md)
- [Aktueller Prüfbericht (0.13.1)](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Pruefbericht.md)
- [Frühere Veröffentlichungsprüfung (0.13.0)](RELEASE-REVIEW.md)
- [Prüfnachweise](evidence/README.md)
- [Entwicklung & Build](DEVELOPMENT.md)

## Lizenzen & Quellcode

- Originaler Anwendungscode: [GPL-3.0-only](LICENSE) mit [zusätzlichen Erlaubnissen](ADDITIONAL_PERMISSION.md).
- Drittanbieter, Modelle, Schrift und Microsoft-Runtime behalten ihre eigenen Bedingungen: [THIRD_PARTY.md](THIRD_PARTY.md), [PROVENANCE.md](PROVENANCE.md) und [NOTICE](NOTICE).
- Vollständiger Quellcode zu Version 0.13.1: [Diktator-Source.zip](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Source.zip).
