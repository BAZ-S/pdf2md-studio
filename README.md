# PDFtoMD — High-Fidelity PDF-to-Markdown Desktop Studio

**PDFtoMD** verwandelt komplexe PDF-Dokumente lokal, blitzschnell und ohne Cloud-Abhängigkeit in sauberes, strukturtreues **GitHub-Flavored Markdown (GFM)** — inklusive **Live-Split-Ansicht** mit Original-PDF-Viewer, editierbarem Markdown-Editor und gerenderter Tabellen-Vorschau.

> **100 % lokal & datenschutzfreundlich:** Alle Parsing-, Layout- und Export-Schritte laufen vollständig offline auf deinem Rechner (Linux, macOS, Windows) — keine Cloud, keine Telemetrie, kein API-Token nötig.

### Highlights auf einen Blick
- **Eigenständige Rust-Core-Engine (`pdf2md-core`):** Dekodiert Content-Streams, `ToUnicode`-CMaps, `Encoding-Differences`, Type0/Type1/Type3-Schriften sowie Spalten-, Listen-, Code- und Tabellenstrukturen mit automatischem Roundtrip-Fidelity-Check.
- **Interaktive Split-Oberfläche (React + TypeScript + PDF.js):** Original-PDF links, editierbares Markdown und gerenderte Tabellen-Vorschau rechts — inklusive synchronisiertem Scrollen (`Sync-Scroll`), Batch-Warteschlange und Einzel-/ZIP-Export.
- **Plattformübergreifend startklar:** Als eigenständige Desktop-Binary (`pdf2md-desktop`) mit automatischem Browser-Start auf **Linux, macOS und Windows** oder optional als native **Tauri 2**-App.

---

## Schnellstart

Das Programm ist eine einzelne, eigenständige Datei: Die Oberfläche ist eingebettet und öffnet sich im Standardbrowser. Es gibt keine Installation und keine festen Pfade.

| System | Starten |
| --- | --- |
| Linux | `./start.sh` |
| macOS | Doppelklick auf `start.command` (oder `./start.sh`) |
| Windows | Doppelklick auf `start.bat` |

Beim ersten Start wird einmalig gebaut; dafür müssen [Node.js](https://nodejs.org) und [Rust](https://rustup.rs) installiert sein. Danach startet das Programm sofort. Mit `--rebuild` wird nach Code-Änderungen neu gebaut.

Die fertige Datei liegt unter `target/release/pdf2md-desktop` (Windows: `pdf2md-desktop.exe`) und lässt sich an eine beliebige Stelle kopieren und weitergeben, allerdings nur für dasselbe Betriebssystem. Fertige Dateien für Linux, Windows und macOS baut der GitHub-Actions-Workflow (`.github/workflows/ci.yml`) bei jedem Push; bei einem Tag `v*` werden sie an das Release angehängt.

- Läuft das Programm bereits, öffnet ein weiterer Start nur das Browserfenster.
- Beenden: Terminalfenster schließen bzw. `Strg+C`; ohne Terminal `pkill pdf2md-desktop`.
- `--no-browser` startet nur den lokalen Dienst (`http://127.0.0.1:48291`).
- OCR für gescannte PDFs ist optional und braucht Tesseract auf dem `PATH` (Linux: `tesseract` + Sprachpakete `deu`/`eng`, macOS: `brew install tesseract tesseract-lang`, Windows: UB-Mannheim-Installer).

Die Tauri-Variante mit eigenem Fenster (`src-tauri/`, Abschnitt „Build-Anleitung") ist weiterhin im Projekt, aber optional und braucht zusätzliche Systempakete sowie echte App-Icons.

---

## Funktionen & Eigenschaften

- **Drei-Zustände-GUI**:
  - **1. Import**: Drag & Drop aufs Fenster oder Datei-Dialog, Batch-Import mehrerer Dokumente, OCR-Sprachauswahl.
  - **2. Verarbeitung**: Asynchrone Queue mit Fortschrittsbalken pro Datei, Abbruchfunktion und robuster Fehlerbehandlung (Einzelfehler blockieren nicht den gesamten Batch).
  - **3. Vorschau**: Split-View mit seitenweise gerendertem PDF (Canvas/PDF.js) links, editierbarem Markdown mit Live-Vorschau rechts und synchronem Scrollen.
- **Intelligente Konvertierungs-Heuristiken (`pdf2md-core`)**:
  - **Überschriften**: Baseline-Körpertextgröße (`body_size`) ermitteln und relative Fontgrößen-Cluster auf `#`–`######` mappen.
  - **Absätze**: Zeilenumbrüche innerhalb von Absätzen glätten, Silbentrennung (`Doku-\nment` → `Dokument`, Soft-Hyphens) zusammensetzen und seitenübergreifende Absätze nahtlos verbinden.
  - **Listen**: Bullet-Points (`•`, `–`, `▪`, `●`, `*`), nummerierte Listen (`1.`, `Schritt 1:`) und Formular-Checkboxen (`☐`, `☑`) inkl. Einrückungshierarchie.
  - **Tabellen**: Spalten-Ausrichtung von Textboxen analysieren, leere Spalten prunen, Ausgabe als GFM-Tabelle oder Fallback auf HTML-`<table>` bei komplexen / verbundenen Zellen.
  - **Code-Blöcke**: Monospace-Schriften (`Courier`, `Consolas`, `Mono` etc.) erkennen, Einrückung erhalten und in ```` ``` ```` einfassen.
  - **Inline-Formatierung**: Fett- und Kursiv-Schriftstile aus Font-Deskriptoren übernehmen, doppelte Formatierungsmarkierungen mergen.
  - **Kopf-/Fußzeilen & Seitenzahlen**: Wiederkehrenden Text und Paginierung (`Seite X von Y`) über mehrere Seiten hinweg automatisch filtern.
  - **Mehrspaltige Layouts**: Gutter-Erkennung trennt linke und rechte Spalten und stellt die korrekte Lesereihenfolge sicher.
  - **OCR-Fallback**: Scans und textarme Seiten automatisch erkennen und per lokaler Tesseract-Engine verarbeiten (umschaltbar: `deu`, `eng`, `deu+eng`).
  - **Export**: Einzelne `.md`-Datei oder ZIP-Archiv für Batches, Bilder wahlweise als Base64 inline oder separater `assets/`-Ordner.

---

## Architektur

Das Projekt ist als modularer Workspace aufgebaut:

```
├── crates/
│   └── pdf2md-core/            # Eigenständige Rust-Crate (unabhängig von GUI testbar)
│       ├── src/
│       │   ├── model.rs        # Zwischenmodell (DocumentModel, Block, Inline AST)
│       │   ├── pdf_parser.rs   # PDF-Byte-Parsing, Content-Streams, Encodings
│       │   ├── markdown_writer.rs # GFM & HTML Rendering, Bild-Optionen
│       │   ├── stats.rs        # Roundtrip- & Texttreue-Analyse (Wortanzahl-Abgleich)
│       │   └── heuristics/     # Einzelne Heuristik-Module
│       │       ├── headings.rs
│       │       ├── paragraphs.rs
│       │       ├── lists.rs
│       │       ├── tables.rs
│       │       ├── code_blocks.rs
│       │       ├── headers_footers.rs
│       │       ├── columns.rs
│       │       ├── footnotes.rs
│       │       ├── inline.rs
│       │       └── ocr.rs
│       └── tests/              # 24 Unit-, Snapshot- und Roundtrip-Tests inkl. Fixtures
├── src/                        # React + TypeScript + Tailwind CSS Frontend
│   ├── App.tsx                 # Zustandsmaschine (empty -> processing -> result)
│   ├── components/
│   │   ├── DropZone.tsx        # Drag & Drop und Datei-Auswahl
│   │   ├── QueueView.tsx       # Asynchrone Batch-Warteschlange
│   │   ├── SplitPreview.tsx    # Split-View Koordinator
│   │   ├── PdfViewer.tsx       # Lokales PDF-Rendering mit Canvas
│   │   ├── MarkdownEditor.tsx  # Editierbares Markdown mit Sync-Scroll
│   │   └── ExportModal.tsx     # Export als .md oder ZIP
│   └── services/
│       └── tauriBridge.ts      # Brücke zu Tauri Commands mit Browser-Fallback
└── src-tauri/                  # Tauri 2 Shell (Rust)
    ├── tauri.conf.json
    └── src/
        ├── main.rs
        ├── lib.rs
        └── commands.rs         # Tauri IPC Commands
```

---

## Build-Anleitung pro Betriebssystem

### Voraussetzungen (alle Plattformen)

1. **Rust**: Aktuelle Stable-Version (`rustup default stable`)
2. **Node.js**: v20+ und **pnpm**: `npm install -g pnpm`

---

### 1. Linux (Ubuntu, Debian, Fedora)

#### Systempakete installieren

**Debian / Ubuntu**:
```bash
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev \
                        build-essential \
                        curl \
                        wget \
                        file \
                        libssl-dev \
                        libayatana-appindicator3-dev \
                        librsvg2-dev \
                        tesseract-ocr \
                        tesseract-ocr-deu \
                        tesseract-ocr-eng
```

**Fedora**:
```bash
sudo dnf install -y webkit2gtk4.1-devel \
                    openssl-devel \
                    libappindicator-gtk3-devel \
                    librsvg2-devel \
                    tesseract \
                    tesseract-langpack-deu \
                    tesseract-langpack-eng
```

#### Build ausführen
```bash
# Frontend-Abhängigkeiten installieren & bauen
pnpm install
pnpm build

# Tests der Konvertierungs-Crate ausführen
cargo test -p pdf2md-core

# Tauri Desktop App (.AppImage & .deb) erstellen
pnpm tauri build
```
Die fertigen Pakete liegen unter: `src-tauri/target/release/bundle/appimage/` und `bundle/deb/`.

---

### 2. macOS (.dmg, Universal Binary)

#### Vorbereitung
- Xcode Command Line Tools installieren:
  ```bash
  xcode-select --install
  ```
- Optional (für OCR):
  ```bash
  brew install tesseract tesseract-lang
  ```
- Rust Targets für Universal Binary hinzufügen:
  ```bash
  rustup target add aarch64-apple-darwin
  rustup target add x86_64-apple-darwin
  ```

#### Build ausführen
```bash
pnpm install
pnpm build
pnpm tauri build --target universal-apple-darwin
```
Das fertige `.dmg` liegt unter `src-tauri/target/universal-apple-darwin/release/bundle/dmg/`.

---

### 3. Windows (.msi)

#### Vorbereitung
- Microsoft C++ Build Tools (Visual Studio Installer)
- WebView2 Runtime (unter Windows 10/11 standardmäßig vorinstalliert)
- Optional: Tesseract für Windows im Standardpfad `C:\Program Files\Tesseract-OCR`

#### Build ausführen
```powershell
pnpm install
pnpm build
pnpm tauri build
```
Der MSI-Installer liegt unter `src-tauri/target/release/bundle/msi/`.

---

## Tests ausführen

Die Kern-Crate `pdf2md-core` enthält umfassende Heuristik-, Snapshot- und Roundtrip-Tests:

```bash
# Alle Tests ausführen (inklusive Snapshot- und Roundtrip-Checks)
cargo test -p pdf2md-core

# Snapshot-Tests gegen Fixtures
cargo test --test snapshot_tests

# Roundtrip-Fidelity-Check (gegen das anonymisierte Beispieldokument sample_document.pdf)
cargo test --test roundtrip_tests -- --nocapture
```

Alle Tests inklusive Heuristik-, Snapshot- und Roundtrip-Fidelity-Checks (`single_column.pdf`, `tables.pdf`, `lists.pdf`, `sample_document.pdf`) laufen vollständig ohne personenbezogene Daten oder externe Dienste.

---

## Was die Konvertierung noch nicht optimal kann (Ehrliche Limitationen)

Stand der Textextraktion (`fonts.rs`, `text_extract.rs`): eigene Auswertung von ToUnicode-CMaps, Encoding-Differences, eingebetteten Type1-Kodierungen (pdfTeX), Type0- und Type3-Schriften, Glyphenbreiten, Form-XObjects und AES-verschlüsselten PDFs. Bekannte Lücken:

- **Gescannte PDFs / Handschrift**: Seiten ohne Textebene liefern keinen Text. Die OCR-Anbindung rendert noch keine Seiten; solche Dateien werden als „kein Text extrahiert" gemeldet statt als 100 % treu.
- **Formeln**: Hoch- und Tiefstellungen werden als `^` / `_` geschrieben, abgesetzte Brüche und mehrzeilige Formeln aber nicht als LaTeX rekonstruiert.
- **Bilder und Vektorgrafiken** werden nicht extrahiert.
- **Quelltext in Proportionalschrift** (listings-Standardstil) wird nur anhand der Zeilenenden erkannt; einzelne Schlüsselwörter können gesperrt erscheinen (`i n t`).


1. **Stark verschachtelte, rahmenlose Formulare mit unregelmäßigen Freitextzeilen**:
   - Wenn Formularfelder horizontal und vertikal unregelmäßig ohne Gitterlinien angeordnet sind (wie z.B. gestaffelte Adressaufkleber und Freitext-Ausfüllfelder nebeneinander), werden sie als aufeinanderfolgende Textblöcke oder Tabellenzeilen interpretiert.
2. **Mathe-Formeln und Vektorgrafiken**:
   - Komplexe mathematische Formeln (LaTeX-Notation) werden derzeit als normaler Fließtext oder Textfragmente extrahiert und nicht in MathJax/KaTeX-Syntax (`$...$`) rekonstruiert.
   - Vektor-Diagramme (Pfade) werden als Text extrahiert; reine Vektorzeichnungen ohne Rasterbild werden nicht als eigenständiges Bild gerendert.
3. **Sehr unregelmäßige Zeilenhöhen und dekorative Initialen**:
   - Große Schmuckbuchstaben (Drop Caps) am Absatzanfang können als isolierte Buchstabenzeile vor dem Absatz erkannt werden.
4. **Scans mit starker Verzerrung oder schlechter Auflösung**:
   - Bei schief eingescannten Seiten hängt die Qualität direkt von der Vorverarbeitung durch Tesseract ab. Stark rotierte Scans ohne Deskewing-Filter weisen verminderte OCR-Genauigkeit auf.
5. **Rechts-nach-Links-Schriften (RTL)**:
   - Hebräische oder arabische PDFs mit komplexer Glyphen-Umkehrung werden in der Lesereihenfolge der Content-Stream-Operatoren verarbeitet.
