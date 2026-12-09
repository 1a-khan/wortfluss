# Wortfluss installieren und benutzen

*English: [INSTALL.md](INSTALL.md)*

Wortfluss macht aus Sprache Text, in jedem Programm: Taste halten, sprechen, loslassen, und
der Text wird dort getippt, wo der Cursor steht. Außerdem verbessert es markierten Text und
macht aus Vorlesungen oder Besprechungen Notizen.

**Download:** immer von der offiziellen Seite
**[github.com/1a-khan/wortfluss/releases/latest](https://github.com/1a-khan/wortfluss/releases/latest)**
(Abschnitt *Assets*). Danach aktualisiert sich Wortfluss selbst.

## 1. API-Schlüssel besorgen (5 Minuten, einmalig)

Wortfluss schickt Ihre Sprache an einen Spracherkennungsdienst Ihrer Wahl, mit **Ihrem
eigenen Schlüssel**. Sie zahlen also nur, was Sie nutzen (oft gar nichts).

**Empfohlen: Groq** (der kostenlose Tarif reicht für normales Diktieren):

1. Auf [console.groq.com](https://console.groq.com) registrieren (Google-Konto oder E-Mail).
2. **API Keys** → **Create API Key** öffnen, einen Namen vergeben, z. B. „Wortfluss“.
3. Den Schlüssel kopieren (beginnt mit `gsk_`). Sie fügen ihn in Schritt 3 ein.

Alternativen: OpenRouter, OpenAI oder Mistral; die Einrichtung erklärt jeden Dienst.
Halten Sie den Schlüssel geheim: nicht per E-Mail schicken und nirgends veröffentlichen.

## 2. Installieren

### Windows 10 / 11

1. **`Wortfluss-Setup-<Version>.exe`** von der
   [Download-Seite](https://github.com/1a-khan/wortfluss/releases/latest) herunterladen.
2. Doppelklicken. Windows zeigt eventuell *„Der Computer wurde durch Windows geschützt“*
   (das Installationsprogramm ist noch nicht signiert): **Weitere Informationen** →
   **Trotzdem ausführen**.
3. Durch die Installation klicken. Administratorrechte sind nicht nötig.
   **„Wortfluss bei der Anmeldung starten“** angehakt lassen.
4. Am Ende **„Wortfluss jetzt einrichten“** angehakt lassen und **Fertigstellen** klicken.

**Ist das sicher? (Warnungen von Virenscannern)** Wortfluss muss Dinge tun, die
Virenscanner auch bei Spionage-Software sehen: Es achtet auf seine Diktiertaste, nimmt das
Mikrofon auf, schickt den Ton an den gewählten Sprachdienst, fügt Text in andere Apps ein
und aktualisiert sich selbst. Ein Scanner kann deshalb warnen, vor allem solange das
Programm noch nicht signiert ist.

- Prüfen, ob es die echte Datei ist: Rechtsklick auf `vtt.exe` → **Eigenschaften** →
  **Details** zeigt *Wortfluss*, *MIAK IT (Ammad Khan)* und die Version. Die Datei
  `SHA256SUMS` auf der Download-Seite enthält die Prüfsumme jeder Datei.
- Der vollständige Quellcode ist öffentlich:
  [github.com/1a-khan/wortfluss](https://github.com/1a-khan/wortfluss). Ton und Text
  gehen nur an den eingerichteten Dienst; sonst fragt Wortfluss nur bei GitHub nach
  Updates.
- Wenn ein Scanner das Programm blockiert, bitte uns (oder dem Hersteller des Scanners)
  Bescheid geben, damit es freigegeben wird. Firmen-PCs: Die IT kann den Ordner
  `%LOCALAPPDATA%\Programs\Wortfluss` freigeben.

### Linux (Ubuntu und andere Distributionen, Wayland oder X11)

Ein Terminal öffnen und diese Befehle nacheinander ausführen:

```bash
# 1. Programm herunterladen und installieren
mkdir -p ~/.local/bin
curl -L -o ~/.local/bin/vtt https://github.com/1a-khan/wortfluss/releases/latest/download/vtt-linux-x86_64
chmod +x ~/.local/bin/vtt

# 2. Diktiertaste und Tippen erlauben (fragt einmal pro Computer nach Ihrem Passwort)
sudo usermod -aG input "$USER"
echo 'KERNEL=="uinput", GROUP="input", MODE="0660", OPTIONS+="static_node=uinput"' \
  | sudo tee /etc/udev/rules.d/80-vtt-uinput.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Dann **ab- und wieder anmelden** (einmalig nötig für Schritt 2), wieder ein Terminal öffnen
und ausführen:

```bash
vtt setup
```

Falls `vtt` nicht gefunden wird: `~/.local/bin/vtt setup`.
Schritt 2 erlaubt Wortfluss, die Diktiertaste zu sehen und für Sie zu tippen. Jedes Programm
in der Gruppe `input` kann die Tastatur lesen; nutzen Sie das daher auf Computern, die nur
Sie verwenden.

## 3. Ersteinrichtung

Die Einrichtung (ein Fenster mit Fragen) fragt:

1. **Dienst:** *Groq* wählen (oder den, für den Sie einen Schlüssel haben).
2. **API-Schlüssel:** den Schlüssel aus Schritt 1 einfügen. Er wird sofort geprüft und
   verschlüsselt auf Ihrem Computer gespeichert.
3. **Gesprochene Sprache:** z. B. Deutsch, oder *automatisch*, wenn Sie die Sprache wechseln.
4. **Diktiertaste:** die Taste drücken, die Sie beim Sprechen halten möchten.
   Standard: **rechte Strg-Taste**.
5. **Mikrofon** und **Start bei der Anmeldung:** die Vorgaben passen.

Danach läuft Wortfluss im Hintergrund. Sie sehen sein Symbol im Infobereich / in der
Taskleiste (unter Windows evtl. hinter dem kleinen Pfeil ^ neben der Uhr).

**Linux mit GNOME (z. B. Ubuntu):** Wortfluss installiert eine kleine GNOME-Erweiterung für
die Zuhör-Blase und das Einfügen. Wenn eine Meldung darum bittet, **einmal ab- und wieder
anmelden**, damit GNOME sie lädt. Bis dahin funktioniert alles, der Text wird nur getippt
statt eingefügt, und es gibt keine Blase.

## 4. Im Alltag

| Sie möchten … | So geht's |
|---|---|
| **Diktieren** | In ein Textfeld klicken, **rechte Strg-Taste halten**, sprechen, loslassen. Der Text erscheint nach etwa einer Sekunde. |
| Sehen, dass es zuhört | Ein kurzer Piepton und eine kleine Blase mit bewegter Schallwelle neben dem Text-Cursor (in Apps, die ihren Cursor nicht melden: unten am Bildschirm). Graue Punkte: Der Text ist unterwegs. |
| **Markierten Text verbessern oder übersetzen** | Text markieren, **Strg+Alt+R**: siehe [Abschnitt 5](#5-text-umschreiben-und-übersetzen). |
| **Vorlesung, Video oder Besprechung mitschreiben** | **Strg+Alt+S** startet und stoppt; Transkript und Notizen landen in *Dokumente/vtt* (Symbol → *Ordner mit Transkripten öffnen*). Andere Personen nur mit deren Einverständnis aufnehmen. |
| Einstellungen ändern | Symbol → *Alle Einstellungen …* (oder **Strg+Alt+V**), Startmenü → *Wortfluss settings*, oder `vtt setup`. |
| Prüfen, ob alles funktioniert | `vtt check` (Windows: in der Eingabeaufforderung) |
| Sehen, wie viel Zeit Sie sparen | Symbol in der Taskleiste anklicken, oder `vtt usage` (siehe [Abschnitt 6](#6-wie-viel-zeit-spare-ich)) |
| Hilfe | Startmenü → *Wortfluss help*, oder `vtt help` |

Tipps:

- In ganzen Sätzen sprechen; Satzzeichen werden automatisch gesetzt.
- Namen und Fachbegriffe: Symbol → *Alle Einstellungen …* → *Phrases*, oder
  `vtt phrases add "Name, Begriff"`.
- Die Oberfläche folgt der Systemsprache (English, Deutsch, Türkçe, Español, Polski, Italiano).
- Der Text wird **eingefügt** (schnell, jede Sprache und Emojis). Die Zwischenablage wird dafür
  kurz benutzt und danach zurückgesetzt, vorher Kopiertes ist also weiterhin da. (Linux: Ein
  kopiertes Bild wird ersetzt.) Lieber Buchstabe für Buchstabe tippen lassen? *Alle
  Einstellungen …* → *Put text in by pasting* → No.
- Blase ausschalten: *Alle Einstellungen …* → *Listening bubble at the text cursor*.

**Das Menü am Wortfluss-Symbol** (Taskleiste / oben rechts): oben steht, ob Wortfluss
bereit ist und wie viel Zeit Sie diesen Monat gespart haben. Darunter: Sitzung starten
(Computer-Ton, Mikrofon oder Anruf), Transkript-Ordner öffnen, Text umschreiben,
Rechtschreibkorrektur an/aus, Halten oder Umschalten, Mikrofon wählen, Einstellungen,
Updates und *Wortfluss beenden*.

## 5. Text umschreiben und übersetzen

Funktioniert in jedem Programm: E-Mail, Chat, Browser, Word …

1. Den Text **markieren**.
2. **Strg+Alt+R** drücken. Ein Fenster zeigt den markierten Text und darunter den Vorschlag.
3. Einen **Stil** wählen, mit der Maus oder den Tasten **1–6**:
   **Korrigieren** (nur Fehler), **Professionell**, **Zwanglos**, **Höflich**, **#social**
   (für Beiträge, mit Hashtags) oder **Emojis hinzufügen**.
   Der Text bleibt dabei in seiner Sprache.
4. **Ersetzen** (oder **Enter**) setzt den Vorschlag an die Stelle des markierten Texts.
   **Kopieren** legt ihn in die Zwischenablage, **Abbrechen** (oder **Esc**) schließt das
   Fenster, ohne etwas zu ändern. Sie können den Vorschlag vorher auch selbst bearbeiten.

![Das Umschreiben-Fenster: oben die Stile, darunter der markierte Text und der korrigierte Vorschlag](images/umschreiben.png)

**In eine andere Sprache übersetzen:** unter *Übersetzen in* die Sprache wählen (22 Sprachen)
und **Übersetzen** drücken. Übersetzt wird nach Sinn, nicht Wort für Wort, und im gewählten
Stil: Ein höflicher Text bleibt höflich. Mit **Originalsprache** geht es zurück.

![Dieselbe Geschichte, ins Englische übersetzt](images/uebersetzen.png)

*Das Beispiel ist absichtlich voller Fehler und frei erfunden.*

## 6. Wie viel Zeit spare ich?

Sprechen ist etwa dreimal so schnell wie Tippen. Wortfluss rechnet mit, wie viel Zeit Sie
das spart:

- **Im Menü am Symbol:** *„Diesen Monat gespart: 3 h 40 min“*
- **Genauer:** `vtt usage` zeigt heute, diesen Monat und insgesamt, große Werte auch in
  Arbeitstagen (8 Stunden) und Arbeitsmonaten.

So wird gerechnet: Zeichen, die Wortfluss für Sie geschrieben hat, geteilt durch Ihre
Tippgeschwindigkeit, minus der Zeit, die Sie gesprochen haben. Nur Diktate zählen, keine
Sitzungen. Gespeichert wird nur die *Anzahl* der Zeichen, nie der Text.

**Ihre Tippgeschwindigkeit:** Ohne Angabe rechnet Wortfluss mit 40 Wörtern pro Minute, dem
Durchschnitt. Ihre eigene messen: `vtt typing-test` (einen Satz abtippen, etwa 30 Sekunden),
oder festlegen mit `vtt set typing-speed`.

## 7. Feedback und Fehler melden

**Ein Problem direkt aus Wortfluss melden:** Tray-Symbol → **Problem melden** →
**Fehlerbericht auf GitHub öffnen**. (Zeigt das Umschreiben-Fenster einen Fehler, macht der
Knopf **Problem melden** dasselbe; im Terminal: `vtt report`.) Ihr Browser öffnet das
Fehlerformular, in dem Version, System, Sprachdienst und die letzten Fehler schon eingetragen
sind. Ergänzen Sie, was Sie getan haben, prüfen Sie den Text und klicken Sie auf **Create**.
Vorher wird nichts gesendet.

Wortfluss lässt Ihre API-Schlüssel, diktierten Text, Mitschriften und Sitzungsnamen weg und
ersetzt Ihren Benutzernamen und die Namen von Mikrofonen. Kein GitHub-Konto? **Bericht als
Datei speichern (zum Mailen)** im selben Menü (oder `vtt report --save`) schreibt denselben
Bericht in eine Textdatei, die Sie per E-Mail schicken können.

Etwas anderes funktioniert nicht, oder Ihnen fehlt etwas? Bitte melden:
**[github.com/1a-khan/wortfluss/issues/new/choose](https://github.com/1a-khan/wortfluss/issues/new/choose)**
(kostenloses GitHub-Konto nötig). Dort gibt es ein kurzes Formular für Fehler und eines für
Ideen. Hilfreich sind: was Sie getan haben, was passiert ist, und die Ausgabe von `vtt check`.

Bitte **niemals** Ihren API-Schlüssel oder private Texte in eine Meldung schreiben: Meldungen
sind öffentlich. Sicherheitsprobleme bitte vertraulich melden (siehe
[SECURITY.md](../SECURITY.md)).

## 8. Updates

Nichts zu tun: Wortfluss sucht alle paar Stunden nach neuen Versionen und installiert sie im
Hintergrund, wenn Sie gerade nicht diktieren. Es werden nur vom Herausgeber signierte
Versionen angenommen. Danach meldet es *„Wortfluss wurde auf Version X aktualisiert.“*
Sofort prüfen: Symbol → *Nach Updates suchen* (meldet Suche und Download), oder
`vtt update`. Linux mit GNOME: Bittet ein Update ums Ab- und Anmelden, das bei Gelegenheit
tun.

## 9. Deinstallieren

- **Windows:** Einstellungen → Apps → *Wortfluss* → Deinstallieren (oder Startmenü →
  *Uninstall Wortfluss*). Einstellungen und Transkripte bleiben in `%APPDATA%\Wortfluss` und
  *Dokumente\vtt*; bei Bedarf von Hand löschen.
- **Linux:** `vtt stop`, `vtt autostart off`, dann `~/.local/bin/vtt` löschen, und wenn Sie
  möchten `~/.config/vtt` (Einstellungen) und `~/Documents/vtt` (Transkripte).

## Probleme?

1. `vtt check` ausführen: prüft Schlüssel, Mikrofon, Tastaturzugriff und Autostart und sagt,
   was zu tun ist.
2. In einem Programm, das **als Administrator** läuft, erscheint nichts (Windows): Das lässt
   Windows nicht zu; das Programm normal starten.
3. Linux: Der Text wird langsam getippt statt eingefügt, oder es gibt keine Blase: einmal ab-
   und wieder anmelden (dann lädt GNOME die Wortfluss-Erweiterung). Im Terminal erscheint
   `^V`: Bitte melden, welches Terminal-Programm es ist.
4. Eine App zeigt seltsame oder doppelte Buchstaben: prüfen, ob *Put text in by pasting*
   eingeschaltet ist (`vtt set paste`).
5. Weiterhin Probleme: [Problem melden](https://github.com/1a-khan/wortfluss/issues/new/choose)
   (siehe [Abschnitt 7](#7-feedback-und-fehler-melden)), oder [MIAK IT](https://miak-it.de)
   kontaktieren.

---
Wortfluss wird von Ammad Khan, [MIAK IT](https://miak-it.de) entwickelt. Frei und quelloffen
(Apache License 2.0).
