# Installing and using Wortfluss

*Deutsch: [INSTALL.de.md](INSTALL.de.md)*

Wortfluss turns your voice into text in any app: hold a key, speak, let go, and the text is
typed where your cursor is. It can also rewrite selected text and turn lectures or meetings
into notes.

**Download:** always from the official page
**[github.com/1a-khan/wortfluss/releases/latest](https://github.com/1a-khan/wortfluss/releases/latest)**
(section *Assets*). After that, Wortfluss updates itself.

## 1. Get an API key (5 minutes, once)

Wortfluss sends your speech to a speech-recognition service of your choice, using **your own
key**, so you only pay for what you use (often nothing).

**Recommended: Groq** (free plan is enough for normal dictation):

1. Go to [console.groq.com](https://console.groq.com) and sign up (Google account or email).
2. Open **API Keys** → **Create API Key**, give it a name such as "Wortfluss".
3. Copy the key (starts with `gsk_`). You will paste it in step 3.

Alternatives: OpenRouter, OpenAI or Mistral; the setup explains each one.
Keep the key private: don't send it by email or post it anywhere.

## 2. Install

### Windows 10 / 11

1. Download **`Wortfluss-Setup-<version>.exe`** from the
   [releases page](https://github.com/1a-khan/wortfluss/releases/latest).
2. Double-click it. Windows may show *"Windows protected your PC"* (the installer is not
   code-signed yet): click **More info** → **Run anyway**.
3. Click through the installer. No administrator rights are needed. Leave
   **"Start Wortfluss when I log in"** ticked.
4. At the end, leave **"Set up Wortfluss now"** ticked and click **Finish**.

**Is it safe? (virus scanner warnings)** Wortfluss has to do things that virus scanners
also see in spy software: it watches for its dictation key, records the microphone, sends
the audio to the speech service you chose, puts text into other apps and updates itself.
So a scanner may warn about it, especially while the program is not code-signed yet.

- Check that the file is the real one: right-click `vtt.exe` → **Properties** →
  **Details** shows *Wortfluss*, *MIAK IT (Ammad Khan)* and the version. The
  `SHA256SUMS` file on the release page lists the checksum of every download.
- The complete source code is public:
  [github.com/1a-khan/wortfluss](https://github.com/1a-khan/wortfluss). Your audio and
  text go only to the service you set up; besides that, Wortfluss only asks GitHub for
  updates.
- If a scanner blocks it, please tell us (or the scanner's maker) so it can be cleared.
  Company PCs: your IT can allow it for the folder
  `%LOCALAPPDATA%\Programs\Wortfluss`.

### Linux (Ubuntu and other distributions, Wayland or X11)

Open a terminal and run these commands one by one:

```bash
# 1. Download and install the program
mkdir -p ~/.local/bin
curl -L -o ~/.local/bin/vtt https://github.com/1a-khan/wortfluss/releases/latest/download/vtt-linux-x86_64
chmod +x ~/.local/bin/vtt

# 2. Allow the dictation key and typing (asks for your password, once per computer)
sudo usermod -aG input "$USER"
echo 'KERNEL=="uinput", GROUP="input", MODE="0660", OPTIONS+="static_node=uinput"' \
  | sudo tee /etc/udev/rules.d/80-vtt-uinput.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Then **log out and log back in** (needed once for step 2), open a terminal again and run:

```bash
vtt setup
```

If `vtt` is not found, run `~/.local/bin/vtt setup` instead.
Step 2 lets Wortfluss see the dictation key and type for you. Any program in the `input`
group can read the keyboard, so use this on computers where you are the only user.

## 3. First setup

The setup (a window with questions) asks:

1. **Service:** choose *Groq* (or the one you have a key for).
2. **API key:** paste the key from step 1. It is checked at once and stored encrypted on
   your computer.
3. **Language you speak:** e.g. German, or *automatic* if you switch languages.
4. **Dictation key:** press the key you want to hold while speaking. Default: **Right Ctrl**.
5. **Microphone** and **start at login:** the defaults are fine.

Wortfluss then runs in the background. You will see its icon in the tray / notification area
(on Windows maybe under the small arrow ^ next to the clock).

**Linux with GNOME (e.g. Ubuntu):** Wortfluss installs a small GNOME extension for the
listening bubble and for pasting. When a message asks you to, **log out and back in once**
so GNOME loads it. Until then everything works, the text is just typed instead of pasted
and there is no bubble.

## 4. Daily use

| You want to... | Do this |
|---|---|
| **Dictate** | Click into any text field, **hold Right Ctrl**, speak, let go. The text appears after about a second. |
| Know it is listening | A short beep, and a small bubble with a moving sound wave next to the text cursor (in apps that don't report their cursor: at the bottom of the screen). Grey dots: the text is on its way. |
| **Improve or translate selected text** | Select text, press **Ctrl+Alt+R**: see [section 5](#5-rewrite-and-translate-text). |
| **Transcribe a lecture, video or meeting** | **Ctrl+Alt+S** starts and stops; the transcript and notes land in *Documents/vtt* (tray → *Open transcripts folder*). Only record people with their consent. |
| Change settings | Tray icon → *All settings...* (or **Ctrl+Alt+V**), Start menu → *Wortfluss settings*, or `vtt setup`. |
| Check that everything works | `vtt check` (Windows: in a command window) |
| See how much time you save | Click the tray icon, or `vtt usage` (see [section 6](#6-how-much-time-do-i-save)) |
| Help | Start menu → *Wortfluss help*, or `vtt help` |

Tips:

- Speak in whole sentences; punctuation is added automatically.
- Names and special words: tray → *All settings...* → *Phrases*, or `vtt phrases add "Name, Word"`.
- The interface follows your system language (English, Deutsch, Türkçe, Español, Polski,
  Italiano).
- The text is **pasted** (fast, any language and emoji). Your clipboard is used for a moment
  and then put back, so something you copied before is still there afterwards. (Linux: a
  copied image is replaced.) Prefer typing letter by letter? *All settings...* → *Put text in
  by pasting* → No.
- Turn the bubble off: *All settings...* → *Listening bubble at the text cursor*.

**The menu at the Wortfluss icon** (taskbar / top bar): at the top it says whether Wortfluss
is ready and how much time you saved this month. Below: start a session (computer sound,
microphone or call), open the transcripts folder, rewrite text, spelling correction on/off,
hold or toggle, choose the microphone, settings, updates and *Quit Wortfluss*.

## 5. Rewrite and translate text

Works in every program: email, chat, browser, Word …

1. **Select** the text.
2. Press **Ctrl+Alt+R**. A window shows the selected text and the suggestion below it.
3. Pick a **tone** with the mouse or the keys **1–6**: **Correct** (only mistakes),
   **Professional**, **Casual**, **Polite**, **#social** (for posts, with hashtags) or
   **Add emojis**. The text stays in its own language.
4. **Replace** (or **Enter**) puts the suggestion where the selected text was. **Copy** puts
   it on the clipboard, **Cancel** (or **Esc**) closes the window without changing anything.
   You can also edit the suggestion first.

![The rewrite window: tones on top, the selected text and the corrected suggestion](images/rewrite.png)

**Into another language:** choose it under *Translate into* (22 languages) and press
**Translate**. It translates the meaning, not word by word, and keeps the tone: a polite text
stays polite. **Original language** goes back.

![The same story, translated into English](images/translate.png)

*The example is full of mistakes on purpose, and made up.*

## 6. How much time do I save?

Speaking is about three times faster than typing. Wortfluss keeps count of the time this
saves you:

- **In the tray menu:** *"Time saved this month: 3 h 40 min"*
- **In detail:** `vtt usage` shows today, this month and all time; large totals also in
  working days (8 hours) and working months.

How it's calculated: the characters Wortfluss typed for you, divided by your typing speed,
minus the time you spent speaking. Only dictations count, not sessions. Only the *number* of
characters is stored, never the text.

**Your typing speed:** without a setting Wortfluss assumes 40 words per minute, the average.
Measure yours with `vtt typing-test` (type one sentence, about 30 seconds), or set it with
`vtt set typing-speed`.

## 7. Feedback and bug reports

**Report a problem from Wortfluss itself:** tray icon → **Report a problem** → **Open bug
report on GitHub**. (When the rewrite window shows an error, its **Report problem** button
does the same; in a terminal: `vtt report`.) Your browser opens the bug form with the
version, your system, the speech service and the last errors already filled in. Add what you
did, check the text, then press **Create**. Nothing is sent before you press it.

Wortfluss leaves out your API keys, dictated text, transcripts and session names, and
replaces your user name and microphone names. No GitHub account? **Save report as file
(to e-mail)** in the same menu (or `vtt report --save`) writes the same report to a text file
you can send by e-mail.

Something else doesn't work, or you're missing something? Please tell us:
**[github.com/1a-khan/wortfluss/issues/new/choose](https://github.com/1a-khan/wortfluss/issues/new/choose)**
(free GitHub account needed). There's a short form for bugs and one for ideas. Helpful: what
you did, what happened, and the output of `vtt check`.

**Never** put your API key or private text into a report: reports are public. Security
problems please report privately (see [SECURITY.md](../SECURITY.md)).

## 8. Updates

Nothing to do: Wortfluss looks for new versions every few hours and installs them in the
background when you are not dictating. Only versions signed by the publisher are accepted.
After the update a message says *"Wortfluss was updated to version X"*.
To check at once: tray icon → *Check for updates* (it tells you when it is searching and
downloading), or `vtt update`. Linux with GNOME: if an update asks you to log out and back in,
do so when convenient.

## 9. Uninstall

- **Windows:** Settings → Apps → *Wortfluss* → Uninstall (or Start menu → *Uninstall Wortfluss*).
  Your settings and transcripts stay in `%APPDATA%\Wortfluss` and *Documents\vtt*; delete
  them by hand if you want.
- **Linux:** `vtt stop`, `vtt autostart off`, then delete `~/.local/bin/vtt`, and if you like
  `~/.config/vtt` (settings) and `~/Documents/vtt` (transcripts).

## Problems?

1. Run `vtt check`: it tests the key, microphone, keyboard access and autostart and says
   what to fix.
2. Nothing appears in a program that runs **as administrator** (Windows): Windows doesn't
   allow that; start that program normally.
3. Linux: the text is typed slowly instead of pasted, or there is no bubble: log out and back
   in once (GNOME loads the Wortfluss extension then). Text in a terminal shows `^V`: tell us
   which terminal program it is.
4. An app shows strange or doubled letters: make sure *Put text in by pasting* is on
   (`vtt set paste`).
5. Still stuck: [report a problem](https://github.com/1a-khan/wortfluss/issues/new/choose)
   (see [section 7](#7-feedback-and-bug-reports)), or contact [MIAK IT](https://miak-it.de).

---
Wortfluss is made by Ammad Khan, [MIAK IT](https://miak-it.de). Free and open source
(Apache License 2.0).
