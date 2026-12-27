# studytui

A lightweight study manager for the terminal: subjects, tasks, exams, assignments, projects, notes, a timer, Grok AI, themes and Lua plugins. Mouse and keyboard both work. Runs on Linux, macOS and Windows.

## A note from the developer

This is my first large Rust project, so please expect a fair share of errors. If you find any, email me at vgtarun@icloud.com or tarunstudy2009@gmail.com.
If you have a feature idea, please try building it yourself, ideally as a plugin, since studytui supports Lua plugins. If it's essential functionality, I'll do my best to help.
Contributing: please don't use AI to write code for this project, as AI-written code will be rejected. Treat it as a chance to learn how to contribute. Using AI for READMEs and other documentation is fine, since it saves time.
Hey and please dont barge me to add Vim commands! cause I myself never used vim I use fresh IDE and this project took many inspiration from its design language and way of working !

I hope you enjoy the software!

## Showcase ( Requested) 
[![STUDYTUI Showcase](https://youtube.com)](https://youtu.be/sOw2Nk9UqS4)


## 1. Install

You need two folders side by side: `studytui` (app) and `studytui-plugins`.

### Linux
1. Install a C compiler and Rust:
   - Debian/Ubuntu: `sudo apt install build-essential`
   - Fedora: `sudo dnf install gcc make`
   - Arch: `sudo pacman -S base-devel`
   - Rust: get rustup from https://rustup.rs
2. Run:
   ```
   sh studytui/install.sh
   sh studytui-plugins/install.sh
   ```
3. If you see `studytui: command not found`:
   ```
   echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc && source ~/.bashrc
   ```

### macOS
1. `xcode-select --install`, then install Rust from https://rustup.rs
2. Run the two `sh` commands above.
3. If the command is not found, use the PATH line above with `~/.zshrc` instead of `~/.bashrc`.
4. If theme colors look wrong in Terminal, use iTerm2, WezTerm, Ghostty or kitty.

### Windows 10/11
1. Install **Visual Studio Build Tools** with "Desktop development with C++".
2. Install Rust from https://rustup.rs
3. In PowerShell, from the folder holding both folders:
   ```
   powershell -ExecutionPolicy Bypass -File studytui\install.ps1
   powershell -ExecutionPolicy Bypass -File studytui-plugins\install.ps1
   ```
4. Open a new **Windows Terminal** window and run `studytui`.

## 2. First steps
1. Open **Subjects**, press `a` and add a subject.
2. Add tasks and exams. Dates are `YYYY-MM-DD`, or `+3` for three days from now.
3. **Home** shows unfinished items that are overdue or due within 14 days.
4. Click a subject in the sidebar to see only its items. Click **All** to go back.

## 3. Controls

| Key | Action |
|---|---|
| `a` | Add (on Grok: ask) |
| `e` / `Enter` | Edit or open |
| `d` | Delete |
| `Space` | Mark done |
| `+` | Progress +10% |
| `p` | Pin (on Timer: pause) |
| `/` | Search (empty clears) |
| `g` | Ask Grok |
| `o` | Start Pomodoro |
| `t` | Theme |
| `:` | Command menu |
| `Tab` | Next tab |
| `q` | Quit |

Mouse: click tabs, subjects and buttons; click a selected row again to open it; wheel scrolls.

## 4. Notes
Select a note and press `Enter` to edit it. The editor is `$EDITOR`, else nano (Linux, macOS) or Notepad (Windows). Save and close to return. Write `[[Other note title]]` to link notes.

## 5. Timer
On the **Timer** tab press `a` and type `[day] [time] minutes label`:
- `45 Physics` (start by hand)
- `14:30 45 Physics` (daily)
- `Mon 09:00 60 Maths` (Mondays)

`Enter` start, `o` Pomodoro, `p` pause, `s` skip, `x` stop, `d` delete the selected block. Timed blocks start only while the app is open and the timer is idle.

## 6. Configuration
Edit `.studytui/config.txt` in your home folder, then choose **Reload config** from `:`.
```
tabs = Home, Subjects, Tasks, Notes, Timer, Plugins
show_clock = true
show_timer = true
title = My Study
pomodoro = 25 5 15 4
```
The last line means work, short break, long break (minutes) and rounds.

## 7. Themes
Press `t`. To make your own, save `.studytui/themes/mine.json` and restart:
```
{"bg":"101010","fg":"eeeeee","accent":"ffaa00","bar":"222222","sel":"444444","warn":"ff5555"}
```

## 8. Plugins
On the **Plugins** tab, click a name to turn it on or off and a command to run it. For note commands, select a note in Notes first.

| Plugin | Use |
|---|---|
| media_sync | Attach pictures and PDFs, simple formulae, Google Drive push/pull |
| revision, leitner, flashcards | Spaced review. Card lines: `question :: answer` |
| focus, countdown | Focus sessions, open task count |
| exam_planner, exam_banner | Plan topics before an exam, days left |
| daily_planner, syllabus, timetable | Planning |
| attendance, grades, past_papers | Records and calculations |
| mistake_log, feynman | Learn from gaps |
| citations, calendar_export, weekly_report | References, `.ics` file, summary |
| backup, git_sync, units | Daily data copy, version history, converter |

**Only install plugins you trust. They can read, change and run things on your computer.**

### Google Drive
Install rclone, run `rclone config` and create a Google Drive remote named `gdrive`. Pull before you start, push when you finish. Edits are not merged.

### Git
Install git and set `user.name` and `user.email`. To upload, add your own **private** remote inside `.studytui`.

### Write a plugin
Save a `.lua` file in `.studytui/plugins/` and restart:
```lua
study.command("Say hello", function()
  study.ask("Your name", function(n) study.notify("Hello " .. n) end)
end)
```
Also available: `study.home(fn)`, `study.add(kind, title, subject, due)`, `study.show(title, lines)`, `study.lines/write/append(name, ...)`, `study.open(path)`, `study.data`, `study.current`, `study.dir`, `study.os`.

## 9. Groq AI (optional)
Now in erlier version we used paid grok AI cause I was dumb the free AI token of nominal open models we available in groq a different last letter very good i guess ! Now with version 0.2.0 you will get a inbuilt easy to enter API key directly in the main app without hassle !


## 10. Data, backup and removal
Everything is in `.studytui` in your home folder. Copy it to back up or move computers. To uninstall, run `cargo uninstall studytui`, then delete that folder if you no longer want your data.

## 11. Troubleshooting
- **Build fails on `lua`:** the C compiler or Build Tools are missing.
- **"Enlarge terminal":** make the window at least 60x16.
- **Plugins tab empty:** run the plugin installer, then restart.
- **Attachment or sync fails on Windows:** try a folder path with only English characters.
  
## Updating
Now for all fresh install of the software since the program still doesnt have full fledged updation mechanishm which I will soon fix ! Please make sure after install go to rease section and retrive the .sh update file and run it it will get the latest changes and bring it right to you ! without much complicated workarounds ! as far as plugin updation there is no current method to update plugins I seriously will need to check its working but for now plugins are more one time feature addition need something else try a different plugin if any of you have intuitve mechnism please suggest it !

## Full plugin guide
See [studytui-plugins/README.md](studytui-plugins/README.md).
