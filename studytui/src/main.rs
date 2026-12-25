use chrono::{Duration as Days, Local, NaiveDate, Timelike};
use crossterm::{cursor, event::{self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind}, execute, queue, style::{Color, Print, SetBackgroundColor, SetForegroundColor}, terminal::{self, EnterAlternateScreen, LeaveAlternateScreen}};
use mlua::{Function, Lua, LuaSerdeExt, Table};
use serde_json::{json, Value};
use std::{collections::HashMap, error::Error, fs, io::{self, BufRead, BufReader, BufWriter, Write}, path::{Path, PathBuf}, rc::Rc, sync::mpsc, thread, time::{Duration, SystemTime}};

const TABS: [&str; 10] = ["Home", "Subjects", "Tasks", "Exams", "Assignments", "Projects", "Notes", "Grok", "Plugins", "Timer"];
const KEYS: [&str; 10] = ["", "subjects", "tasks", "exams", "assignments", "projects", "notes", "", "", ""];
const FIELDS: [&[&str]; 10] = [&[], &["title", "info"], &["title", "subject", "due", "priority"], &["title", "subject", "due", "info"],
    &["title", "subject", "due", "progress"], &["title", "subject", "due", "progress"], &["title", "subject", "tags"], &[], &[], &[]];
// name bg fg accent bar sel warn. Parsed at startup, so no per-theme allocations beyond the name.
const THEMES: &str = "mocha 1e1e2e cdd6f4 89b4fa 313244 45475a f38ba8
nord 2e3440 eceff4 88c0d0 3b4252 4c566a bf616a
light fafafa 303030 005faf e4e4e4 c6dafc c4262e
dracula 282a36 f8f8f2 bd93f9 21222c 44475a ff5555
gruvbox 282828 ebdbb2 fabd2f 3c3836 504945 fb4934
tokyo-night 1a1b26 c0caf5 7aa2f7 24283b 33467c f7768e
rose-pine 191724 e0def4 c4a7e7 26233a 403d52 eb6f92
everforest 2d353b d3c6aa a7c080 343f44 475258 e67e80
solarized-dark 002b36 93a1a1 268bd2 073642 184956 dc322f
solarized-light fdf6e3 475b62 1f6fa8 eee8d5 ddd6c1 b8282a
latte eff1f5 4c4f69 1e66f5 dce0e8 bcc0cc d20f39
monokai 272822 f8f8f2 a6e22e 3e3d32 57584f f92672
moonlight 17172a e6e3f5 b4a7f5 24243c 3b3a5e f5a0c0
classic-blue 000080 ffffff ffff55 0000a8 008080 ff7777
matrix 000000 33ff66 aaffaa 002200 004d1a ffcc00
high-contrast 000000 ffffff ffff00 222222 0044aa ff4040
catppuccin-frappe 303446 c6d0f5 8caaee 414559 51576d e78284
catppuccin-macchiato 24273a cad3f5 c6a0f6 363a4f 494d64 ed8796
one-dark 282c34 abb2bf 61afef 21252b 3e4451 e06c75
github-dark 0d1117 c9d1d9 58a6ff 161b22 264f78 f85149
github-light ffffff 24292f 0969da eaeef2 b6d6fd cf222e
ayu-dark 0b0e14 bfbdb6 ffb454 131721 273747 f07178
ayu-mirage 1f2430 cccac2 ffcc66 242936 33415e f28779
kanagawa 1f1f28 dcd7ba 7e9cd8 2a2a37 2d4f67 ff5d62
nightfox 192330 cdcecf 719cd6 212e3f 2b3b51 c94f6d
synthwave 262335 ffffff ff7edb 34294f 495495 fe4450
cyberpunk 000b1e 0abdc6 ea00d9 091833 133e7c ff5370
palenight 292d3e a6accd 82aaff 32374d 444267 ff5370
oceanic 1b2b34 d8dee9 6699cc 343d46 4f5b66 ec5f67
zenburn 3f3f3f dcdccc f0dfaf 4f4f4f 5f5f5f cc9393
sakura fff5f7 4a2f3a b03060 fce0e7 f7c6d4 c01030
sepia f4ecd8 433422 8b4513 e8dcc0 d8c8a0 a02020
forest 0f1f17 d7e8d9 6fcf97 173024 265c42 ff8a65
crimson 1a0b0e f2dede ff5c7a 2d1218 57202e ffb000
amber-crt 140c00 ffb000 ffd060 241800 4a3200 ff5533
paper ffffff 000000 0000aa dddddd bbbbbb aa0000";
const THEME_KEYS: [&str; 6] = ["bg", "fg", "accent", "bar", "sel", "warn"];
const CONFIG: &str = "# studytui config. Save, then run 'Reload config' from the : menu\ntabs = Home, Subjects, Tasks, Exams, Assignments, Projects, Notes, Timer, Grok, Plugins\nshow_clock = true\nshow_timer = true\ntitle =\n# work, short break, long break (minutes), rounds\npomodoro = 25 5 15 4\n";
// Hard cap for the plugin VM. A runaway plugin gets a Lua "not enough memory" error instead of eating the device's RAM.
const LUA_MEM_LIMIT: usize = 48 << 20;
// Grok history: how many messages we keep in RAM, and how many we send per request.
const CHAT_KEEP: usize = 60;
const CHAT_SEND: usize = 20;
const PRELUDE: &str = r#"study={_cmds={},_names={},_home={},_out={}}
function study.command(n,f) study._cmds[n]=f; table.insert(study._names,n) end
function study.home(f) table.insert(study._home,f) end
function study.notify(m) table.insert(study._out,{"notify",tostring(m)}) end
function study.add(k,t,s,d) table.insert(study._out,{"add",tostring(k),tostring(t),tostring(s or ""),tostring(d or "")}) end
function study.ask(title,f) study._cb=f; table.insert(study._out,{"ask",tostring(title)}) end
function study.show(title,lines) local m={"show",tostring(title)}; for _,l in ipairs(lines) do m[#m+1]=tostring(l) end; table.insert(study._out,m) end
function study.lines(n) local t,f={},io.open(study.dir.."/files/"..n..".txt"); if f then for l in f:lines() do t[#t+1]=l end; f:close() end; return t end
function study.write(n,t) local f=assert(io.open(study.dir.."/files/"..n..".txt","w")); for _,l in ipairs(t) do f:write(l.."\n") end; f:close() end
function study.append(n,l) local p=study.dir.."/files/"..n..".txt"; local nl,r="",io.open(p,"rb"); if r then if r:seek("end")>0 then r:seek("end",-1); if r:read(1)~="\n" then nl="\n" end end; r:close() end; local f=assert(io.open(p,"a")); f:write(nl..l.."\n"); f:close() end
function study.q(s) if study.os=="windows" then return '"'..s:gsub('"','')..'"' end return "'"..s:gsub("'","'\\''").."'" end
function study.open(p) if study.os=="windows" then os.execute('start "" '..study.q(p)) else os.execute((study.os=="macos" and "open " or "xdg-open ")..study.q(p).." >/dev/null 2>&1 &") end end
function study.reload() table.insert(study._out,{"reload",""}) end"#;

#[derive(Clone, Copy)]
struct Theme { bg: Color, fg: Color, accent: Color, bar: Color, sel: Color, warn: Color }
fn hex(s: &str, d: u32) -> Color {
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(d);
    Color::Rgb { r: (n >> 16) as u8, g: (n >> 8) as u8, b: n as u8 }
}
fn theme(c: [&str; 6]) -> Theme {
    let d = [0x1e1e2e, 0xcdd6f4, 0x89b4fa, 0x313244, 0x45475a, 0xf38ba8];
    let h = |i: usize| hex(c[i], d[i]);
    Theme { bg: h(0), fg: h(1), accent: h(2), bar: h(3), sel: h(4), warn: h(5) }
}
/// Borrowing field read: no allocation (the old version cloned a String on every call, including inside sort comparators).
fn st<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(Value::as_str).unwrap_or("") }
fn left(v: &Value, today: NaiveDate) -> Option<i64> {
    NaiveDate::parse_from_str(st(v, "due"), "%Y-%m-%d").ok().map(|d| (d - today).num_days())
}
fn date(t: String) -> String {
    match t.strip_prefix('+').and_then(|n| n.parse::<u16>().ok()) {
        Some(n) => (Local::now().date_naive() + Days::days(n as i64)).format("%Y-%m-%d").to_string(),
        None => t,
    }
}
fn label(v: &Value, k: usize, today: NaiveDate) -> String {
    let mark = if st(v, "done") == "1" { "[x]" } else if st(v, "pin") == "1" { " * " } else { "[ ]" };
    let due = match left(v, today) { Some(d) if d < 0 => format!("OVERDUE {}d", -d), Some(0) => "TODAY".into(), Some(d) => format!("in {d}d"), None => String::new() };
    let mut t = format!("{mark} {:<8} {}  {}  {due}", TABS[k].trim_end_matches('s'), st(v, "title"), st(v, "subject"));
    if k == 4 || k == 5 {
        let p = st(v, "progress").parse::<usize>().unwrap_or(0).min(100);
        t += &format!("  [{:<10}] {p}%", "#".repeat(p / 10));
    }
    t
}
/// Reads data.json. Refuses (with a helpful message) to start on a damaged file instead of overwriting it.
fn load_data(p: &Path) -> Result<Value, Box<dyn Error>> {
    let mut d: Value = match fs::File::open(p) {
        Ok(f) => serde_json::from_reader(BufReader::new(f))
            .map_err(|e| format!("{} is damaged ({e}). Restore a copy from the backups folder next to it.", p.display()))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => json!({}),
        Err(e) => return Err(e.into()),
    };
    if !d.is_object() { return Err(format!("{} is not a studytui data file", p.display()).into()); }
    for k in KEYS.iter().filter(|k| !k.is_empty()) {
        match d[*k].as_array_mut() {
            Some(a) => a.retain(Value::is_object), // non-object items would panic on edit
            None => d[*k] = json!([]),
        }
    }
    Ok(d)
}

#[derive(Clone)]
enum Act { Field { k: usize, idx: Option<usize>, n: usize, item: Value }, Search, Ask, Delete(usize, usize), Theme, Palette, Plugin, Show, Block, Pomo }
struct Modal { title: String, buf: String, opts: Vec<String>, sel: usize, act: Act }
#[derive(Clone, Copy)]
enum Hit { Tab(usize), Subject(usize), Row(usize), Key(char), Pick(usize) }

struct App {
    dir: PathBuf, data: Value, themes: Vec<(String, Theme)>, theme: usize,
    tab: usize, sel: usize, subject: String, search: String, status: String,
    hits: Vec<(u16, u16, u16, Hit)>, modal: Option<Modal>, lua: Lua,
    chat: Vec<(bool, String)>, rx: Option<mpsc::Receiver<Result<String, String>>>, scroll: usize, quit: bool,
    plugins: Vec<(String, bool, Vec<String>)>, note_id: String,
    cfg: Vec<(String, String)>, tabs: Vec<usize>,
    queue: Vec<(u64, String, bool)>, left: Duration, last: SystemTime, paused: bool, minute: String,
    last_id: i64,
    // Caches. Everything below is derived state, rebuilt lazily and dropped by invalidate()/touch().
    lua_dirty: bool,
    rows_cache: Option<(usize, String, String, Rc<[(usize, usize)]>)>,
    preview_cache: Option<((usize, usize), Rc<[String]>)>,
    home: Option<Vec<String>>,
    links: Option<HashMap<String, Vec<String>>>,
}

const PAD: &str = "                                                                ";
/// Writes `text` clipped/padded to `w` cells without allocating (the old version built two Strings per call).
fn put(o: &mut impl Write, x: u16, y: u16, w: u16, text: &str, fg: Color, bg: Color) -> io::Result<()> {
    queue!(o, cursor::MoveTo(x, y), SetForegroundColor(fg), SetBackgroundColor(bg))?;
    let w = w as usize;
    let mut n = 0;
    for seg in text.split(|c: char| c.is_control()) {
        if n >= w { break; }
        let end = seg.char_indices().nth(w - n).map_or(seg.len(), |(i, _)| i);
        o.write_all(seg[..end].as_bytes())?;
        n += seg[..end].chars().count();
    }
    while n < w { let k = (w - n).min(PAD.len()); o.write_all(PAD[..k].as_bytes())?; n += k; }
    Ok(())
}
fn wrap(t: &str, w: usize) -> Vec<String> {
    let mut out = vec![];
    for line in t.lines() {
        let c: Vec<char> = line.chars().collect();
        if c.is_empty() { out.push(String::new()); }
        for p in c.chunks(w.max(1)) { out.push(p.iter().collect()); }
    }
    out
}
fn term(on: bool) -> io::Result<()> {
    let mut o = io::stdout();
    if on {
        terminal::enable_raw_mode()?;
        execute!(o, EnterAlternateScreen, cursor::Hide)?;
        mouse(&mut o, true)?;
        o.flush()
    } else {
        mouse(&mut o, false)?;
        execute!(o, LeaveAlternateScreen, cursor::Show)?;
        terminal::disable_raw_mode()
    }
}
// Only ask for clicks + wheel (1000) in SGR form (1006). crossterm's EnableMouseCapture also turns on
// any-motion tracking (1003), which floods the app with an event for every pointer move (iPad trackpads!).
#[cfg(unix)]
fn mouse(o: &mut impl Write, on: bool) -> io::Result<()> {
    let s: &[u8] = if on { b"\x1b[?1000h\x1b[?1006h" } else { b"\x1b[?1006l\x1b[?1000l" };
    o.write_all(s)
}
#[cfg(not(unix))]
fn mouse(o: &mut impl Write, on: bool) -> io::Result<()> {
    if on { execute!(o, event::EnableMouseCapture) } else { execute!(o, event::DisableMouseCapture) }
}

impl App {
    fn new() -> Result<Self, Box<dyn Error>> {
        let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"))?;
        let dir = PathBuf::from(home).join(".studytui");
        for d in ["notes", "themes", "plugins", "files", "backups"] { fs::create_dir_all(dir.join(d))?; }
        let data = load_data(&dir.join("data.json"))?;
        let mut themes: Vec<(String, Theme)> = THEMES.lines().filter_map(|l| match l.split_whitespace().collect::<Vec<_>>().as_slice() {
            [n, a, b, c, d, e, f] => Some((n.to_string(), theme([a, b, c, d, e, f]))),
            _ => None,
        }).collect();
        let mut custom: Vec<PathBuf> = fs::read_dir(dir.join("themes"))?.flatten().map(|f| f.path()).filter(|p| p.extension().map_or(false, |e| e == "json")).collect();
        custom.sort();
        for p in custom {
            if let Ok(v) = serde_json::from_slice::<Value>(&fs::read(&p).unwrap_or_default()) {
                themes.push((p.file_stem().unwrap_or_default().to_string_lossy().into(), theme(THEME_KEYS.map(|k| v[k].as_str().unwrap_or("")))));
            }
        }
        let theme = themes.iter().position(|t| Some(t.0.as_str()) == data["theme"].as_str()).unwrap_or(0);
        let status = "Click or press a to add. : palette, q quit".to_string();
        let mut app = App { dir, data, themes, theme, tab: 0, sel: 0, subject: String::new(), search: String::new(), status, hits: vec![], modal: None, lua: Lua::new(),
            chat: vec![], rx: None, scroll: 0, quit: false, plugins: vec![], note_id: String::new(), cfg: vec![], tabs: vec![],
            queue: vec![], left: Duration::ZERO, last: SystemTime::now(), paused: false, minute: String::new(), last_id: 0,
            lua_dirty: true, rows_cache: None, preview_cache: None, home: None, links: None };
        app.load_config()?;
        app.load_plugins()?;
        Ok(app)
    }

    fn load_config(&mut self) -> Result<(), Box<dyn Error>> {
        let p = self.dir.join("config.txt");
        if !p.exists() { fs::write(&p, CONFIG)?; }
        self.cfg = fs::read_to_string(p)?.lines().map(str::trim).filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().into(), v.trim().into())).collect();
        self.tabs = self.conf("tabs").split(',').filter_map(|n| TABS.iter().position(|t| t.eq_ignore_ascii_case(n.trim()))).collect();
        if self.tabs.is_empty() { self.tabs = (0..TABS.len()).collect(); }
        Ok(())
    }
    fn conf(&self, k: &str) -> &str { self.cfg.iter().find(|c| c.0 == k).map_or("", |c| c.1.as_str()) }
    fn blocks(&self) -> Vec<String> { self.data["timers"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect() }
    // a block is: [Mon] [HH:MM] minutes label
    fn parse(b: &str) -> Option<(String, String, u64, String)> {
        let mut w = b.split_whitespace().peekable();
        let day = w.next_if(|x| ["mon", "tue", "wed", "thu", "fri", "sat", "sun"].contains(&x.to_lowercase().as_str())).unwrap_or("").to_lowercase();
        let at = w.next_if(|x| x.contains(':')).map(|x| format!("{x:0>5}")).unwrap_or_default();
        let min: u64 = w.next()?.parse().ok().filter(|m| (1..=600).contains(m))?;
        Some((day, at, min, w.collect::<Vec<_>>().join(" ")))
    }
    fn start(&mut self, q: Vec<(u64, String, bool)>) {
        self.queue = q;
        self.left = Duration::from_secs(self.queue.first().map_or(0, |b| b.0));
        self.last = SystemTime::now();
        self.paused = false;
    }
    fn next_block(&mut self, done: bool) {
        if self.queue.is_empty() { return; }
        let (secs, label, work) = self.queue.remove(0);
        let spent = if done { secs } else { secs.saturating_sub(self.left.as_secs()) } / 60;
        if work && spent > 0 {
            if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(self.dir.join("focus.txt")) { let _ = writeln!(f, "{} {spent}", Local::now().format("%Y-%m-%d")); }
            self.home = None; // focus plugins read focus.txt
        }
        self.status = format!("Finished: {label}");
        let q = std::mem::take(&mut self.queue);
        self.start(q);
    }
    /// Advances clocks. Returns true when something visible changed.
    fn tick(&mut self) -> bool {
        let now = Local::now();
        let stamp = now.format("%Y-%m-%d %H:%M").to_string();
        let mut changed = false;
        if stamp != self.minute {
            // New minute: clock text changed, "in Nd"/Home filtering may have changed at midnight.
            self.minute = stamp;
            self.rows_cache = None;
            self.home = None;
            changed = true;
            if self.queue.is_empty() {
                let (day, at) = (now.format("%a").to_string().to_lowercase(), now.format("%H:%M").to_string());
                if let Some(b) = self.blocks().iter().filter_map(|b| Self::parse(b)).find(|b| b.1 == at && (b.0.is_empty() || b.0 == day)) {
                    self.status = format!("Time for: {}", b.3);
                    print!("\x07");
                    self.start(vec![(b.2 * 60, b.3, true)]);
                }
            }
        }
        if !self.paused && !self.queue.is_empty() {
            // Wall-clock time, not Instant: Instant stops while an iPad/laptop sleeps, so a 25 min
            // pomodoro would silently stretch to hours if the device locked mid-session.
            let mut el = SystemTime::now().duration_since(self.last).unwrap_or_default();
            let before = self.left.as_secs();
            let mut rang = false;
            while !self.queue.is_empty() && el >= self.left { el -= self.left; self.next_block(true); rang = true; }
            self.left = self.left.saturating_sub(el);
            if rang { print!("\x07"); }
            changed |= rang || self.left.as_secs() != before;
        }
        self.last = SystemTime::now();
        changed
    }
    /// How long the main loop may sleep. Idle = wake once per minute (for the clock) instead of 5x per second.
    fn timeout(&self) -> Duration {
        if self.rx.is_some() { return Duration::from_millis(250); }
        if !self.paused && !self.queue.is_empty() {
            return Duration::from_nanos(self.left.subsec_nanos() as u64) + Duration::from_millis(5);
        }
        let now = Local::now();
        let into = now.second() as u64 * 1000 + (now.timestamp_subsec_millis() as u64).min(999);
        Duration::from_millis(60_000u64.saturating_sub(into) + 5)
    }
    fn clock(&self) -> String {
        let mut s = String::new();
        if let (true, Some(b)) = (self.conf("show_timer") != "false", self.queue.first()) {
            let t = self.left.as_secs();
            s = format!("{} {:02}:{:02}{}  ", b.1, t / 60, t % 60, if self.paused { " paused" } else { "" });
        }
        if self.conf("show_clock") != "false" { s += &Local::now().format("%a %H:%M").to_string(); }
        s
    }
    fn load_plugins(&mut self) -> Result<(), Box<dyn Error>> {
        self.lua = Lua::new(); // old VM (and everything plugins allocated) is freed here
        let _ = self.lua.set_memory_limit(LUA_MEM_LIMIT);
        self.lua.load(PRELUDE).exec()?;
        let study: Table = self.lua.globals().get("study")?;
        study.set("os", std::env::consts::OS)?;
        study.set("dir", self.dir.to_string_lossy().to_string())?;
        self.lua_dirty = true;
        self.sync_lua();
        self.plugins.clear();
        let root = self.dir.join("plugins");
        let mut files: Vec<PathBuf> = vec![];
        let mut dirs = vec![root.clone()];
        dirs.extend(fs::read_dir(&root)?.flatten().map(|f| f.path()).filter(|p| p.is_dir()));
        dirs.sort();
        for d in dirs {
            let mut found: Vec<PathBuf> = fs::read_dir(d)?.flatten().map(|f| f.path()).filter(|p| p.extension().map_or(false, |e| e == "lua")).collect();
            found.sort();
            files.extend(found);
        }
        let names: Table = study.get("_names")?;
        for f in files {
            let name: String = f.strip_prefix(&root)?.with_extension("").to_string_lossy().into();
            let on = !self.data["disabled"].as_array().map_or(false, |d| d.iter().any(|v| v.as_str() == Some(name.as_str())));
            let before = names.raw_len();
            if on {
                // fs::read (bytes) instead of read_to_string: one non-UTF-8 plugin used to abort startup entirely.
                let r = fs::read(&f).map_err(|e| e.to_string())
                    .and_then(|src| self.lua.load(src.as_slice()).set_name(format!("={name}")).exec().map_err(|e| e.to_string()));
                if let Err(e) = r { self.status = format!("{name}: {e}"); }
            }
            let cmds = (before + 1..=names.raw_len()).filter_map(|i| names.get::<String>(i).ok()).collect();
            self.plugins.push((name, on, cmds));
        }
        let _ = self.lua.gc_collect();
        self.home = None;
        Ok(())
    }
    /// Pushes `data` into Lua only when it changed and Lua is about to run (it used to be re-converted on every save).
    fn sync_lua(&mut self) {
        if !self.lua_dirty { return; }
        if let Ok(t) = self.lua.globals().get::<Table>("study") {
            // Drop the old copy and collect first, so peak memory is one copy of the data, not two.
            let _ = t.set("data", mlua::Value::Nil);
            let _ = self.lua.gc_collect();
            if let Ok(v) = self.lua.to_value(&self.data) {
                if t.set("data", v).is_ok() { self.lua_dirty = false; }
            }
        }
    }
    fn clear_cb(&self) {
        // Releases the pending study.ask callback (and everything its closure captured).
        if let Ok(t) = self.lua.globals().get::<Table>("study") { let _ = t.set("_cb", mlua::Value::Nil); }
    }
    fn home_lines(&mut self) -> Vec<String> {
        self.sync_lua();
        let mut out = vec![];
        if let Ok(study) = self.lua.globals().get::<Table>("study") {
            if let Ok(fs) = study.get::<Table>("_home") {
                for f in fs.sequence_values::<Function>().flatten() {
                    let line = f.call::<String>(()).unwrap_or_else(|e| e.to_string());
                    if !line.is_empty() { out.push(line); }
                }
            }
            // Home widgets must not queue UI messages; discard anything they pushed so _out can't grow forever.
            if let Ok(t) = self.lua.create_table() { let _ = study.set("_out", t); }
        }
        out
    }
    fn prows(&self) -> Vec<(usize, Option<usize>)> {
        let mut r = vec![];
        for (i, p) in self.plugins.iter().enumerate() {
            r.push((i, None));
            r.extend((0..p.2.len()).map(|c| (i, Some(c))));
        }
        r
    }
    fn activate(&mut self) -> Result<(), Box<dyn Error>> {
        match self.prows().get(self.sel).copied() {
            Some((i, Some(c))) => { let cmd = self.plugins[i].2[c].clone(); self.run_cmd(&cmd)?; }
            Some((i, None)) => {
                let name = self.plugins[i].0.clone();
                let mut d = self.data["disabled"].as_array().cloned().unwrap_or_default();
                if self.plugins[i].1 { d.push(json!(name)); } else { d.retain(|v| v.as_str() != Some(name.as_str())); }
                self.data["disabled"] = Value::Array(d);
                self.status = format!("{name} {}", if self.plugins[i].1 { "disabled" } else { "enabled" });
                self.save();
                self.load_plugins()?;
            }
            None => {}
        }
        Ok(())
    }
    fn run_cmd(&mut self, name: &str) -> Result<(), Box<dyn Error>> {
        self.sync_lua();
        let study: Table = self.lua.globals().get("study")?;
        let cur = self.data["notes"].as_array().into_iter().flatten().find(|v| st(v, "id") == self.note_id)
            .map(|v| json!({"id": st(v, "id"), "title": st(v, "title"), "path": self.note_path(v).to_string_lossy()}));
        match cur { Some(v) => study.set("current", self.lua.to_value(&v)?)?, None => study.set("current", mlua::Value::Nil)? }
        if let Ok(f) = study.get::<Table>("_cmds")?.get::<Function>(name) {
            if let Err(e) = f.call::<()>(()) { self.status = e.to_string(); }
            self.drain()?;
        }
        self.invalidate(); // plugins may have written notes or files
        Ok(())
    }

    /// Drop derived view state (rows, preview, home widgets, backlinks).
    fn invalidate(&mut self) { self.rows_cache = None; self.preview_cache = None; self.home = None; self.links = None; }
    /// Data changed: views and the Lua copy are stale.
    fn touch(&mut self) { self.lua_dirty = true; self.invalidate(); }
    fn save(&mut self) {
        let tmp = self.dir.join("data.tmp");
        // Stream straight to disk (no whole-file String), fsync, then atomically rename.
        // Without the fsync a crash/power loss right after saving can leave an empty data.json.
        let r = (|| -> io::Result<()> {
            let mut f = BufWriter::new(fs::File::create(&tmp)?);
            serde_json::to_writer_pretty(&mut f, &self.data)?;
            let f = f.into_inner().map_err(|e| e.into_error())?;
            f.sync_all()?;
            fs::rename(&tmp, self.dir.join("data.json"))
        })();
        if let Err(e) = r { self.status = format!("Save failed: {e}"); }
        self.touch();
    }
    fn item(&self, k: usize, i: usize) -> &Value { &self.data[KEYS[k]][i] }
    fn note_path(&self, v: &Value) -> PathBuf { self.dir.join("notes").join(format!("{}.md", st(v, "id"))) }

    fn matches(&self, k: usize, v: &Value, q: &str) -> bool {
        // Search field values only (the old code searched the JSON text, so "title" matched everything).
        if v.as_object().map_or(false, |o| o.iter().any(|(key, x)| !matches!(key.as_str(), "id" | "done" | "pin") && x.as_str().map_or(false, |s| s.to_lowercase().contains(q)))) { return true; }
        // Stream the note line by line instead of loading the whole file.
        k == 6 && fs::File::open(self.note_path(v)).map_or(false, |f| BufReader::new(f).lines().map_while(Result::ok).any(|l| l.to_lowercase().contains(q)))
    }
    /// Cached: the list used to be rebuilt (and every note re-read when searching) on every key press and redraw.
    fn rows(&mut self) -> Rc<[(usize, usize)]> {
        if let Some((t, s, q, r)) = &self.rows_cache {
            if *t == self.tab && *s == self.subject && *q == self.search { return r.clone(); }
        }
        let r: Rc<[(usize, usize)]> = self.compute_rows().into();
        self.rows_cache = Some((self.tab, self.subject.clone(), self.search.clone(), r.clone()));
        r
    }
    fn compute_rows(&self) -> Vec<(usize, usize)> {
        if self.tab >= 7 { return vec![]; }
        let today = Local::now().date_naive();
        let kinds = if self.tab == 0 { 2..7 } else { self.tab..self.tab + 1 };
        let q = self.search.to_lowercase();
        let mut r = vec![];
        for k in kinds {
            for (i, v) in self.data[KEYS[k]].as_array().into_iter().flatten().enumerate() {
                if k != 1 && !self.subject.is_empty() && st(v, "subject") != self.subject { continue; }
                let (done, d) = (st(v, "done") == "1", left(v, today));
                if self.tab == 0 && self.subject.is_empty() && (done || d.map_or(true, |d| d > 14)) { continue; }
                if !q.is_empty() && !self.matches(k, v, &q) { continue; }
                r.push(((done, st(v, "pin") != "1", d.unwrap_or(i64::MAX)), k, i));
            }
        }
        r.sort_by_key(|e| e.0); // key computed once per item, not once per comparison
        r.into_iter().map(|(_, k, i)| (k, i)).collect()
    }
    /// Backlink index built in one streaming pass over the notes, instead of re-reading every note on every redraw.
    fn links(&mut self) -> &HashMap<String, Vec<String>> {
        if self.links.is_none() {
            let mut m: HashMap<String, Vec<String>> = HashMap::new();
            for n in self.data["notes"].as_array().into_iter().flatten() {
                let Ok(f) = fs::File::open(self.note_path(n)) else { continue };
                let src = st(n, "title");
                for line in BufReader::new(f).lines().map_while(Result::ok) {
                    let mut rest = line.as_str();
                    while let Some(a) = rest.find("[[") {
                        rest = &rest[a + 2..];
                        let Some(b) = rest.find("]]") else { break };
                        let t = rest[..b].rsplit("[[").next().unwrap_or("");
                        if !t.is_empty() {
                            let e = m.entry(t.to_string()).or_default();
                            if e.last().map(String::as_str) != Some(src) { e.push(src.to_string()); }
                        }
                        rest = &rest[b + 2..];
                    }
                }
            }
            self.links = Some(m);
        }
        self.links.get_or_insert_with(HashMap::new)
    }
    fn preview(&mut self, k: usize, i: usize) -> Rc<[String]> {
        if let Some((key, p)) = &self.preview_cache { if *key == (k, i) { return p.clone(); } }
        let v = self.item(k, i);
        let mut out = vec![FIELDS[k].iter().map(|f| format!("{f}: {}", st(v, f))).collect::<Vec<_>>().join(" | ")];
        if k == 6 {
            let (title, path) = (st(v, "title").to_string(), self.note_path(v));
            if let Some(back) = self.links().get(&title).filter(|b| !b.is_empty()) { out.push(format!("Linked from: {}", back.join(", "))); }
            // Only the lines we can show, not the whole note.
            if let Ok(f) = fs::File::open(path) { out.extend(BufReader::new(f).lines().map_while(Result::ok).take(5)); }
        }
        let p: Rc<[String]> = out.into();
        self.preview_cache = Some(((k, i), p.clone()));
        p
    }

    fn draw(&mut self, o: &mut impl Write) -> Result<(), Box<dyn Error>> {
        let (w, h) = terminal::size()?;
        if w < 60 || h < 16 { self.hits.clear(); queue!(o, terminal::Clear(terminal::ClearType::All), cursor::MoveTo(0, 0), Print("Enlarge terminal"))?; o.flush()?; return Ok(()); }
        let t = self.themes[self.theme].1;
        let today = Local::now().date_naive();
        let mut hits = std::mem::take(&mut self.hits); // reuse the allocation across frames
        hits.clear();
        queue!(o, terminal::BeginSynchronizedUpdate)?;
        for y in 0..h { put(o, 0, y, w, "", t.fg, t.bg)?; }
        put(o, 0, 0, w, "", t.fg, t.bar)?;
        let mut x = 1;
        let title = self.conf("title");
        if !title.is_empty() { let n = (title.chars().count() as u16 + 1).min(w / 4); put(o, x, 0, n, title, t.accent, t.bar)?; x += n; }
        for &i in &self.tabs {
            let n = (TABS[i].len() as u16 + 2).min(w.saturating_sub(x));
            put(o, x, 0, n, &format!(" {} ", TABS[i]), if i == self.tab { t.accent } else { t.fg }, if i == self.tab { t.bg } else { t.bar })?;
            hits.push((x, 0, n, Hit::Tab(i)));
            x += n;
        }
        let c = self.clock();
        let n = (c.chars().count() as u16).min(w.saturating_sub(x));
        put(o, w - n, 0, n, &c, t.warn, t.bar)?;
        put(o, 1, 1, 20, "SUBJECTS", t.accent, t.bg)?;
        let subs = self.data["subjects"].as_array().map_or(&[][..], Vec::as_slice);
        for i in 0..(subs.len() + 1).min(h as usize - 5) {
            let y = i as u16 + 2;
            let n = if i == 0 { "" } else { st(&subs[i - 1], "title") };
            let l = if i == 0 { " All".to_string() } else { format!(" {n}") };
            put(o, 0, y, 20, &l, t.fg, if self.subject == n { t.sel } else { t.bg })?;
            hits.push((0, y, 20, Hit::Subject(i)));
        }
        for y in 1..h - 2 { put(o, 20, y, 1, "│", t.bar, t.bg)?; }
        let (mx, mw) = (22, w - 23);
        let head = format!("{} {} {}", TABS[self.tab], self.subject, if self.search.is_empty() { String::new() } else { format!("/{}", self.search) });
        put(o, mx, 1, mw, &head, t.accent, t.bg)?;
        let mut top = 2;
        if self.tab == 0 {
            if self.home.is_none() { self.home = Some(self.home_lines()); }
            for line in self.home.as_deref().unwrap_or_default() {
                if top >= h.saturating_sub(12) { break; }
                put(o, mx, top, mw, line, t.warn, t.bg)?;
                top += 1;
            }
        }
        if self.tab == 7 {
            // Wrap only as much history as fits on screen (newest first), not the whole conversation every frame.
            let room = (h - 2 - top) as usize;
            let mut lines: Vec<String> = vec![];
            for (user, text) in self.chat.iter().rev() {
                let mut part = wrap(&format!("{}: {text}\n ", if *user { "user" } else { "assistant" }), mw as usize);
                part.reverse();
                lines.append(&mut part);
                if lines.len() >= room + self.scroll { break; }
            }
            if self.chat.is_empty() { lines.push("Press a or click [Add/Ask] to ask Grok. Needs XAI_API_KEY.".into()); }
            self.scroll = self.scroll.min(lines.len().saturating_sub(room));
            let vis: Vec<&String> = lines.iter().skip(self.scroll).take(room).collect();
            for (i, l) in vis.iter().rev().enumerate() { put(o, mx, top + i as u16, mw, l, t.fg, t.bg)?; }
        } else if self.tab == 9 {
            let b = self.blocks();
            self.sel = self.sel.min(b.len().saturating_sub(1));
            put(o, mx, top, mw, &format!("Now: {}", self.queue.first().map_or("idle".to_string(), |_| self.clock())), t.warn, t.bg)?;
            put(o, mx, top + 1, mw, "Add: [Mon] [14:30] minutes label. Enter starts a block.", t.fg, t.bg)?;
            let room = (h - top - 5) as usize;
            let first = self.sel.saturating_sub(room.saturating_sub(1));
            for (n, l) in b.iter().enumerate().skip(first).take(room) {
                let y = top + 3 + (n - first) as u16;
                put(o, mx, y, mw, l, t.fg, if n == self.sel { t.sel } else { t.bg })?;
                hits.push((mx, y, mw, Hit::Row(n)));
            }
        } else if self.tab == 8 {
            let rows = self.prows();
            self.sel = self.sel.min(rows.len().saturating_sub(1));
            let target = self.data["notes"].as_array().into_iter().flatten().find(|v| st(v, "id") == self.note_id).map_or("none (select one in Notes)", |v| st(v, "title"));
            put(o, mx, top, mw, &format!("Target note: {target}"), t.accent, t.bg)?;
            let room = (h - top - 3) as usize;
            let first = self.sel.saturating_sub(room.saturating_sub(1));
            for (n, &(i, cmd)) in rows.iter().enumerate().skip(first).take(room) {
                let y = top + 1 + (n - first) as u16;
                let p = &self.plugins[i];
                let l = match cmd { Some(c) => format!("      > {}", p.2[c]), None => format!("[{}] {}", if p.1 { "ON " } else { "OFF" }, p.0) };
                put(o, mx, y, mw, &l, if cmd.is_some() { t.fg } else { t.accent }, if n == self.sel { t.sel } else { t.bg })?;
                hits.push((mx, y, mw, Hit::Row(n)));
            }
        } else {
            let rows = self.rows();
            self.sel = self.sel.min(rows.len().saturating_sub(1));
            let room = (h.saturating_sub(top + 8)) as usize;
            let first = self.sel.saturating_sub(room.saturating_sub(1));
            if rows.is_empty() { put(o, mx, top, mw, "Nothing here yet.", t.fg, t.bg)?; }
            for (n, &(k, i)) in rows.iter().enumerate().skip(first).take(room) {
                let y = top + (n - first) as u16;
                let v = self.item(k, i);
                let warn = st(v, "done") != "1" && left(v, today).map_or(false, |d| d <= 2);
                put(o, mx, y, mw, &label(v, k, today), if warn { t.warn } else { t.fg }, if n == self.sel { t.sel } else { t.bg })?;
                hits.push((mx, y, mw, Hit::Row(n)));
            }
            if let Some(&(k, i)) = rows.get(self.sel) {
                if k == 6 {
                    let id = st(&self.data[KEYS[k]][i], "id");
                    if self.note_id != id { self.note_id = id.to_string(); }
                }
                put(o, mx, h - 8, mw, &"─".repeat(mw as usize), t.bar, t.bg)?;
                for (n, l) in self.preview(k, i).iter().take(5).enumerate() { put(o, mx, h - 7 + n as u16, mw, l, t.fg, t.bg)?; }
            }
        }
        let mut x = 1;
        let timer = [("Add", 'a'), ("Start", '\n'), ("Pomodoro", 'o'), ("Pause", 'p'), ("Skip", 's'), ("Stop", 'x'), ("Del", 'd'), ("Cmds", ':'), ("Quit", 'q')];
        let normal = [("Add/Ask", 'a'), ("Edit", 'e'), ("Del", 'd'), ("Done", ' '), ("+10%", '+'), ("Pin", 'p'), ("Find", '/'), ("Theme", 't'), ("Cmds", ':'), ("Quit", 'q')];
        for &(l, c) in if self.tab == 9 { &timer[..] } else { &normal[..] } {
            let n = l.len() as u16 + 2;
            if x + n >= w { break; }
            put(o, x, h - 2, n, &format!("[{l}]"), t.accent, t.bg)?;
            hits.push((x, h - 2, n, Hit::Key(c)));
            x += n + 1;
        }
        put(o, 0, h - 1, w, &self.status, t.fg, t.bar)?;
        if let Some(m) = &self.modal {
            hits.clear();
            let bw = (w - 10).min(60);
            let bx = (w - bw) / 2;
            put(o, bx, 3, bw, &format!(" {}", m.title), t.bg, t.accent)?;
            if m.opts.is_empty() {
                let n = m.buf.chars().count().saturating_sub(bw as usize - 4);
                put(o, bx, 4, bw, &format!(" {}_", m.buf.chars().skip(n).collect::<String>()), t.fg, t.sel)?;
                put(o, bx, 5, bw, " Enter = OK, Esc = cancel", t.fg, t.bar)?;
            } else {
                let room = h as usize - 7;
                let first = m.sel.saturating_sub(room - 1);
                for (i, op) in m.opts.iter().enumerate().skip(first).take(room) {
                    let y = 4 + (i - first) as u16;
                    put(o, bx, y, bw, &format!(" {op}"), t.fg, if i == m.sel { t.sel } else { t.bar })?;
                    hits.push((bx, y, bw, Hit::Pick(i)));
                }
            }
        }
        self.hits = hits;
        queue!(o, terminal::EndSynchronizedUpdate)?;
        o.flush()?;
        Ok(())
    }

    fn open(&mut self, title: &str, buf: String, opts: Vec<String>, act: Act) {
        let sel = opts.iter().position(|o| *o == buf).unwrap_or(0);
        self.modal = Some(Modal { title: title.into(), buf, opts, sel, act });
    }
    fn field(&mut self, k: usize, idx: Option<usize>, n: usize, item: Value) {
        let f = FIELDS[k][n];
        let mut opts = vec![];
        if f == "subject" && !self.data["subjects"].as_array().map_or(true, |a| a.is_empty()) {
            opts.push("(none)".to_string());
            opts.extend(self.data["subjects"].as_array().into_iter().flatten().map(|v| st(v, "title").to_string()));
        }
        let mut cur = st(&item, f).to_string();
        if cur.is_empty() && f == "subject" { cur = self.subject.clone(); }
        let hint = if f == "due" { "due (YYYY-MM-DD or +days)" } else { f };
        self.open(hint, cur, opts, Act::Field { k, idx, n, item });
    }

    fn submit(&mut self, val: String, act: Act) -> Result<(), Box<dyn Error>> {
        match act {
            Act::Field { k, idx, n, mut item } => {
                let f = FIELDS[k][n];
                if f == "title" && val.trim().is_empty() { self.status = "Title is required".into(); return Ok(()); }
                let val = if val == "(none)" { String::new() } else if f == "due" { date(val) } else { val };
                if f == "due" && !val.is_empty() && NaiveDate::parse_from_str(&val, "%Y-%m-%d").is_err() {
                    self.status = "Bad date".into(); self.field(k, idx, n, item); return Ok(());
                }
                item[f] = json!(val);
                if n + 1 < FIELDS[k].len() { self.field(k, idx, n + 1, item); return Ok(()); }
                match idx {
                    Some(i) => {
                        let old = st(self.item(k, i), "title").to_string();
                        if k == 1 {
                            let new = st(&item, "title").to_string();
                            for key in &KEYS[2..7] { for v in self.data[*key].as_array_mut().into_iter().flatten() { if st(v, "subject") == old { v["subject"] = json!(new); } } }
                            if self.subject == old { self.subject = new; }
                        }
                        if let Some(slot) = self.data[KEYS[k]].get_mut(i) { *slot = item; }
                    }
                    None => self.push(k, item),
                }
                self.save();
            }
            Act::Search => { self.search = val; self.sel = 0; }
            Act::Ask => self.ask(val),
            Act::Delete(k, i) => if val == "Yes" {
                let removed = self.data[KEYS[k]].as_array_mut().filter(|a| i < a.len()).map(|a| a.remove(i));
                if let Some(v) = removed {
                    if k == 6 {
                        // Keep the note body recoverable instead of leaving an orphan (or silently losing it).
                        let p = self.note_path(&v);
                        if p.exists() { let _ = fs::rename(&p, self.dir.join("backups").join(format!("deleted-{}.md", st(&v, "id")))); }
                    }
                    if k == 1 && self.subject == st(&v, "title") { self.subject.clear(); }
                }
                self.save();
            },
            Act::Theme => if let Some(i) = self.themes.iter().position(|t| t.0 == val) { self.theme = i; self.data["theme"] = json!(val); self.save(); },
            Act::Palette => {
                if let Some(i) = val.strip_prefix("Go: ").and_then(|t| TABS.iter().position(|x| *x == t)) { self.tab = i; self.sel = 0; }
                else if val == "Reload config" { self.load_config()?; }
                else if val == INSTALL { self.status = install().unwrap_or_else(|e| format!("Install failed: {e}")); }
                else { self.run_cmd(&val)?; }
            }
            Act::Show => {}
            Act::Block => {
                if Self::parse(&val).is_none() { self.status = "Format: [Mon] [14:30] minutes label".into(); return Ok(()); }
                let mut b = self.blocks(); b.push(val);
                self.data["timers"] = json!(b); self.save();
            }
            Act::Pomo => {
                let p: Vec<u64> = self.conf("pomodoro").split_whitespace().filter_map(|n| n.parse().ok()).collect();
                let g = |i: usize, d: u64| p.get(i).copied().unwrap_or(d).clamp(1, 600);
                let rounds = g(3, 4).min(12);
                let mut q = vec![];
                for r in 1..=rounds {
                    q.push((g(0, 25) * 60, format!("{val} #{r}"), true));
                    q.push((if r == rounds { g(2, 15) } else { g(1, 5) } * 60, "Break".into(), false));
                }
                self.start(q);
            }
            Act::Plugin => {
                self.sync_lua();
                let study: Table = self.lua.globals().get("study")?;
                let f: Option<Function> = study.get("_cb")?;
                study.set("_cb", mlua::Value::Nil)?; // the callback may set a new one (chained questions)
                if let Some(f) = f { if let Err(e) = f.call::<()>(val) { self.status = e.to_string(); } }
                self.drain()?;
                self.invalidate();
            }
        }
        Ok(())
    }
    fn push(&mut self, k: usize, mut item: Value) {
        // Unique even when a plugin adds several items within the same clock tick (ids name note files).
        let id = Local::now().timestamp_micros().max(self.last_id + 1);
        self.last_id = id;
        item["id"] = json!(id.to_string());
        if let Some(a) = self.data[KEYS[k]].as_array_mut() { a.push(item); }
    }
    fn drain(&mut self) -> Result<(), Box<dyn Error>> {
        let study: Table = self.lua.globals().get("study")?;
        let out: Vec<Vec<String>> = study.get::<Table>("_out")?.sequence_values::<Vec<String>>().collect::<Result<_, _>>()?;
        study.set("_out", self.lua.create_table()?)?;
        for m in out {
            let g = |i: usize| m.get(i).map_or("", String::as_str);
            match g(0) {
                "notify" => self.status = g(1).to_string(),
                "ask" => self.open(g(1), String::new(), vec![], Act::Plugin),
                "show" => {
                    let mut lines = m.get(2..).unwrap_or_default().to_vec();
                    if lines.is_empty() { lines.push("Nothing yet".into()); }
                    self.open(g(1), String::new(), lines, Act::Show);
                }
                "reload" => { self.data = load_data(&self.dir.join("data.json"))?; self.touch(); }
                "add" => if let Some(k) = KEYS.iter().position(|k| !k.is_empty() && *k == g(1)) {
                    self.push(k, json!({"title": g(2), "subject": g(3), "due": date(g(4).to_string())}));
                    self.save();
                },
                _ => {}
            }
        }
        Ok(())
    }

    fn ask(&mut self, q: String) {
        if q.trim().is_empty() || self.rx.is_some() { return; }
        let Ok(key) = std::env::var("XAI_API_KEY") else { self.status = "Set XAI_API_KEY first".into(); return; };
        let model = std::env::var("GROK_MODEL").unwrap_or_else(|_| "grok-4.7".into());
        self.chat.push((true, q));
        if self.chat.len() > CHAT_KEEP { self.chat.drain(..self.chat.len() - CHAT_KEEP); }
        // Only recent context is sent: keeps requests (and their JSON copies) small and avoids context-limit errors.
        let msgs: Vec<Value> = self.chat[self.chat.len().saturating_sub(CHAT_SEND)..].iter()
            .map(|(u, c)| json!({"role": if *u { "user" } else { "assistant" }, "content": c})).collect();
        let body = json!({"model": model, "messages": msgs});
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = "Asking Grok...".into();
        thread::spawn(move || {
            let r = ureq::post("https://api.x.ai/v1/chat/completions").set("Authorization", &format!("Bearer {key}"))
                .timeout(Duration::from_secs(180)).send_json(body).map_err(|e| e.to_string())
                .and_then(|r| r.into_json::<Value>().map_err(|e| e.to_string()))
                .and_then(|v| v["choices"][0]["message"]["content"].as_str().map(String::from).ok_or("No answer".to_string()));
            let _ = tx.send(r);
        });
    }
    /// Returns true if a reply (or failure) arrived.
    fn poll_grok(&mut self) -> bool {
        let r = match &self.rx { Some(rx) => rx.try_recv(), None => return false };
        match r {
            Ok(Ok(a)) => {
                self.chat.push((false, a));
                if self.chat.len() > CHAT_KEEP { self.chat.drain(..self.chat.len() - CHAT_KEEP); }
                self.scroll = 0; self.status = "Grok replied".into();
            }
            Ok(Err(e)) => { self.chat.pop(); self.status = format!("Grok error: {e}"); }
            // Worker died without answering: previously rx stayed Some forever and Grok could never be asked again.
            Err(mpsc::TryRecvError::Disconnected) => { self.chat.pop(); self.status = "Grok request failed".into(); }
            Err(mpsc::TryRecvError::Empty) => return false,
        }
        self.rx = None;
        true
    }

    fn edit_note(&mut self, i: usize) -> Result<(), Box<dyn Error>> {
        let path = self.note_path(self.item(6, i));
        let ed = std::env::var("EDITOR").ok().filter(|e| !e.trim().is_empty())
            .unwrap_or_else(|| if cfg!(windows) { "notepad".into() } else { "nano".into() });
        // EDITOR may carry flags ("code -w"); but a bare path with spaces (C:\Program Files\...) must not be split.
        let mut cmd = if Path::new(&ed).exists() { std::process::Command::new(&ed) } else {
            let mut p = ed.split_whitespace();
            let mut c = std::process::Command::new(p.next().unwrap_or("nano"));
            c.args(p);
            c
        };
        term(false)?;
        let r = cmd.arg(&path).status();
        term(true)?;
        self.invalidate(); // body, search hits and backlinks may have changed
        match r {
            Err(e) => self.status = format!("Editor failed: {e}"),
            Ok(s) if !s.success() => self.status = "Editor exited with an error".into(),
            _ => {}
        }
        Ok(())
    }

    fn key(&mut self, code: KeyCode) -> Result<(), Box<dyn Error>> {
        if let Some(mut m) = self.modal.take() {
            match code {
                KeyCode::Esc => { if matches!(m.act, Act::Plugin) { self.clear_cb(); } return Ok(()); }
                KeyCode::Enter => { let v = m.opts.get(m.sel).cloned().unwrap_or(m.buf); return self.submit(v, m.act); }
                KeyCode::Up => m.sel = m.sel.saturating_sub(1),
                KeyCode::Down => m.sel = (m.sel + 1).min(m.opts.len().saturating_sub(1)),
                KeyCode::PageUp => m.sel = m.sel.saturating_sub(10),
                KeyCode::PageDown => m.sel = (m.sel + 10).min(m.opts.len().saturating_sub(1)),
                KeyCode::Home if !m.opts.is_empty() => m.sel = 0,
                KeyCode::End if !m.opts.is_empty() => m.sel = m.opts.len() - 1,
                KeyCode::Backspace => { m.buf.pop(); }
                KeyCode::Char(c) if m.opts.is_empty() => m.buf.push(c),
                _ => {}
            }
            self.modal = Some(m);
            return Ok(());
        }
        let cur = self.rows().get(self.sel).copied();
        match code {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Tab => { let b = &self.tabs; self.tab = b[b.iter().position(|&i| i == self.tab).map_or(0, |i| (i + 1) % b.len())]; self.sel = 0; }
            KeyCode::Char('a') if self.tab == 9 => self.open("[Mon] [14:30] minutes label", String::new(), vec![], Act::Block),
            KeyCode::Enter | KeyCode::Char('\n') if self.tab == 9 => if let Some(b) = self.blocks().get(self.sel).and_then(|b| Self::parse(b)) { self.start(vec![(b.2 * 60, b.3, true)]) },
            KeyCode::Char('d') if self.tab == 9 => { let mut b = self.blocks(); if self.sel < b.len() { b.remove(self.sel); self.data["timers"] = json!(b); self.save(); } }
            KeyCode::Char('o') => self.open("Pomodoro for what?", String::new(), vec![], Act::Pomo),
            KeyCode::Char('p') if self.tab == 9 => { self.paused = !self.paused; self.last = SystemTime::now(); }
            KeyCode::Char('s') if self.tab == 9 => self.next_block(false),
            KeyCode::Char('x') if self.tab == 9 => { self.next_block(false); self.queue.clear(); self.status = "Timer stopped".into(); }
            KeyCode::Up => if self.tab == 7 { self.scroll += 1 } else { self.sel = self.sel.saturating_sub(1) },
            KeyCode::Down => if self.tab == 7 { self.scroll = self.scroll.saturating_sub(1) } else { self.sel += 1 },
            KeyCode::Char('a') => match self.tab {
                7 => self.open("Ask Grok", String::new(), vec![], Act::Ask),
                8 => self.status = "Drop .lua files in ~/.studytui/plugins and restart".into(),
                0 => self.field(2, None, 0, json!({})),
                k => self.field(k, None, 0, json!({})),
            },
            KeyCode::Char('e') => if let Some((k, i)) = cur { self.field(k, Some(i), 0, self.item(k, i).clone()) },
            KeyCode::Enter | KeyCode::Char(' ') if self.tab == 8 => self.activate()?,
            KeyCode::Enter => match cur {
                Some((6, i)) => self.edit_note(i)?,
                Some((1, i)) => { self.subject = st(self.item(1, i), "title").to_string(); self.tab = 0; self.sel = 0; }
                Some((k, i)) => self.field(k, Some(i), 0, self.item(k, i).clone()),
                None => {}
            },
            KeyCode::Char('d') => if let Some((k, i)) = cur { self.open("Delete this item?", "No".into(), vec!["No".into(), "Yes".into()], Act::Delete(k, i)) },
            KeyCode::Char(c @ (' ' | 'p' | '+')) => if let Some((k, i)) = cur {
                if let Some(v) = self.data[KEYS[k]].get_mut(i) {
                    if c == '+' { let p = (st(v, "progress").parse::<u32>().unwrap_or(0) + 10).min(100); v["progress"] = json!(p.to_string()); }
                    else { let f = if c == 'p' { "pin" } else { "done" }; let n = if st(v, f) == "1" { "0" } else { "1" }; v[f] = json!(n); }
                }
                self.save();
            },
            KeyCode::Char('/') => self.open("Search (empty clears)", self.search.clone(), vec![], Act::Search),
            KeyCode::Char('g') => self.open("Ask Grok", String::new(), vec![], Act::Ask),
            KeyCode::Char('t') => { let n = self.themes.iter().map(|t| t.0.clone()).collect(); self.open("Theme", self.themes[self.theme].0.clone(), n, Act::Theme) }
            KeyCode::Char(':') => {
                let mut o: Vec<String> = TABS.iter().map(|t| format!("Go: {t}")).collect();
                let names: Table = self.lua.globals().get::<Table>("study")?.get("_names")?;
                o.extend(names.sequence_values::<String>().flatten());
                o.push(INSTALL.into());
                o.push("Reload config".into());
                self.open("Command palette", String::new(), o, Act::Palette);
            }
            _ => {}
        }
        Ok(())
    }

    fn click(&mut self, x: u16, y: u16) -> Result<(), Box<dyn Error>> {
        let Some(hit) = self.hits.iter().find(|h| h.1 == y && x >= h.0 && x < h.0 + h.2).map(|h| h.3) else { return Ok(()) };
        match hit {
            Hit::Tab(i) => { self.tab = i; self.sel = 0; if i == 7 { self.status = "Press a to ask Grok".into(); } }
            Hit::Subject(n) => {
                self.subject = if n == 0 { String::new() } else { st(&self.data["subjects"][n - 1], "title").to_string() };
                self.tab = 0; self.sel = 0;
            }
            Hit::Row(n) => if self.tab == 8 { self.sel = n; self.activate()? } else if n == self.sel { self.key(KeyCode::Enter)? } else { self.sel = n },
            Hit::Key(c) => self.key(KeyCode::Char(c))?,
            Hit::Pick(i) => if let Some(m) = self.modal.take() {
                match m.opts.get(i).cloned() { Some(v) => self.submit(v, m.act)?, None => self.modal = Some(m) }
            },
        }
        Ok(())
    }

    /// Returns true if the screen needs a redraw.
    fn handle(&mut self, ev: Event) -> Result<bool, Box<dyn Error>> {
        match ev {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                // Ctrl+letter used to act like the bare letter (Ctrl+D opened Delete). AltGr arrives as Ctrl+Alt
                // on Windows, so only plain Ctrl is filtered. Some terminals (incl. iPad ones) send ^H/^J/^M.
                let m = k.modifiers;
                let code = if m.contains(KeyModifiers::CONTROL) && !m.contains(KeyModifiers::ALT) {
                    match k.code {
                        KeyCode::Char('c') => { self.quit = true; return Ok(false); }
                        KeyCode::Char('h') => KeyCode::Backspace,
                        KeyCode::Char('j' | 'm') => KeyCode::Enter,
                        KeyCode::Char(_) => return Ok(false),
                        c => c,
                    }
                } else { k.code };
                self.key(code)?;
            }
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Down(MouseButton::Left) => self.click(m.column, m.row)?,
                MouseEventKind::ScrollUp => self.key(KeyCode::Up)?,
                MouseEventKind::ScrollDown => self.key(KeyCode::Down)?,
                _ => return Ok(false),
            },
            Event::Resize(..) => {}
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn run(&mut self) -> Result<(), Box<dyn Error>> {
        // One big buffer: a frame goes out in a couple of write() calls instead of dozens of 1 KB line-buffer flushes.
        let mut out = BufWriter::with_capacity(32 * 1024, io::stdout());
        let mut dirty = true;
        while !self.quit {
            dirty |= self.poll_grok();
            dirty |= self.tick();
            if dirty { self.draw(&mut out)?; dirty = false; }
            if event::poll(self.timeout())? {
                // Handle every queued event before redrawing once (pastes, wheel bursts, key repeat).
                loop {
                    match self.handle(event::read()?) {
                        Ok(d) => dirty |= d,
                        // A failing plugin/command shows an error instead of killing the app.
                        Err(e) => { self.status = format!("Error: {e}"); dirty = true; }
                    }
                    if self.quit || !event::poll(Duration::ZERO)? { break; }
                }
            }
        }
        Ok(())
    }
}

const INSTALL: &str = "Install as terminal command";
fn install() -> Result<String, Box<dyn Error>> {
    let bin = PathBuf::from(std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"))?).join(".local/bin");
    fs::create_dir_all(&bin)?;
    let (from, to) = (std::env::current_exe()?, bin.join(format!("studytui{}", std::env::consts::EXE_SUFFIX)));
    if to.exists() {
        if fs::canonicalize(&from)? == fs::canonicalize(&to)? { return Ok("Already installed".into()); }
        fs::remove_file(&to)?;
    }
    fs::copy(from, &to)?;
    Ok(format!("Installed {} (~/.local/bin must be in PATH)", to.display()))
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args().any(|a| a == "--install") { println!("{}", install()?); return Ok(()); }
    let mut app = App::new()?;
    // A panic used to leave the terminal in raw mode with the mouse captured. Restore it first, then report.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| { let _ = term(false); hook(info); }));
    term(true)?;
    let r = app.run();
    term(false)?;
    r
}
