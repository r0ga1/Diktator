# Diktator 0.13.1 · Beta

## Windows installieren

| Dein PC | Einmal herunterladen und ausführen |
| :--- | :--- |
| **Intel / AMD · x64** | **[Windows-Installer herunterladen →](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Setup-x64.exe)** |
| **ARM · Snapdragon** | [Windows-Installer ARM64 herunterladen →](https://github.com/r0ga1/Diktator/releases/download/v0.13.1/Diktator-Setup-ARM64.exe) |

**Eine EXE genügt.** Modell und Laufzeit sind enthalten. Setup öffnen → Bedingungen
prüfen → Installieren → anschließend **Diktator im Startmenü** öffnen.
Windows 10/11, etwa 3 GB freier Speicher.

[Installation & Hilfe](https://github.com/r0ga1/Diktator/blob/main/INSTALLATION.md)

## Neu in dieser Version

- Live-Einfügen reagiert robuster auf Fokuswechsel; Text bleibt bei unsicherem Ziel erhalten.
- Einfügen nach Aufnahmeende wird sauber vom laufenden Live-Einfügen getrennt; der Mikrofontest schreibt keinen Text ins Zielprogramm.
- Der Startton folgt erst nach erfolgreich gestarteter Aufnahme.
- Update- und Neustart-Rückmeldungen sind klarer; das Dashboard berücksichtigt den neuen Updateablauf.
- GitHub-Vorlagen und Windows-Build-/Quellpaketprüfungen erleichtern Fehlermeldungen und Beiträge.

Automatische Updates sind standardmäßig an. Signierte und geprüfte Updates werden
beim vollständigen Beenden installiert. Keine URL-Eingabe nötig.

> **Beta:** Setups besitzen noch keine Windows-Authenticode-Signatur.
> Die vorbereiteten Quellen bestehen Rust-Formatprüfung, plattformneutrale Rust-Tests, Go-Tests mit Race-Prüfung und Dashboard-Bootstrap-Prüfung auf dem Mac. Die ursprüngliche Feature-Revision 7d12954 besteht außerdem die nativen Windows-Checks. Die neuen 0.13.1-Setups müssen vor Freigabe auf einem frischen Windows-System geprüft werden; der vorhandene Windows-Nachweis zu 0.13.0 gilt nicht als Abnahme dieser neuen Installer. ARM64 wurde nicht auf realer ARM-Hardware getestet. Die Herausgebersignatur für das automatische Update wird erst bei der Freigabe ergänzt.

<details>
<summary>Quellcode, Prüfsummen und technische Details</summary>

Die unten aufgeführten Zusatzdateien sind für Entwickler und automatische Updates.
Zum Installieren brauchst du nur eine der beiden Setup-EXEs.

- **Diktator-Source.zip:** vollständiger zugehöriger Quellcode einschließlich Abhängigkeiten.
- **Diktator-SHA256SUMS.txt:** Prüfsummen.
- **update.json / update.sig:** signierte Metadaten für den Updater; kein manueller Download nötig.

GPL-3.0-only mit begrenzten zusätzlichen Erlaubnissen für eigenen Code;
Drittanbieter behalten ihre Bedingungen. Details im Quellpaket und im Repository.

</details>
