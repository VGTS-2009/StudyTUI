//! Built-in Markdown note editor with toolbar, live preview, pictures and LaTeX.
use crate::{put, Theme};
use crossterm::{cursor, event::{KeyCode, KeyEvent, KeyModifiers}, queue, style::{Color, Print, SetBackgroundColor, SetForegroundColor}};
use std::{collections::HashMap, fs, io::{self, Write}, path::PathBuf};

const TOOLS: [&str; 13] = ["Save", "Close", "H", "Bold", "Italic", "List", "Todo", "Code", "Table", "Picture", "Formula", "Undo", "View"];
type Pic = Vec<Vec<(Color, Color)>>;
pub struct Editor {
    path: PathBuf, files: PathBuf, lines: Vec<String>, row: usize, col: usize, top: usize, off: usize, view: u8, pscroll: usize,
    ask: Option<(&'static str, String)>, undo: Vec<(Vec<String>, usize, usize)>, tools: Vec<(u16, u16, usize)>, pics: HashMap<(String, u16), Pic>,
    area: (u16, u16), pub msg: String,
}
fn at(s: &str, col: usize) -> usize { s.char_indices().nth(col).map_or(s.len(), |c| c.0) }

fn group(c: &[char], i: &mut usize) -> String {
    if c.get(*i) != Some(&'{') { let r = c.get(*i).map(|x| x.to_string()).unwrap_or_default(); *i += 1; return r; }
    let (start, mut depth) = (*i + 1, 0);
    while *i < c.len() {
        if c[*i] == '{' { depth += 1 } else if c[*i] == '}' { depth -= 1; if depth == 0 { *i += 1; return c[start..*i - 1].iter().collect(); } }
        *i += 1;
    }
    c[start..].iter().collect()
}
fn script(s: &str, up: bool) -> String {
    let from = "0123456789+-=()nixy";
    let to: Vec<char> = if up { "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱˣʸ" } else { "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₙᵢₓᵧ" }.chars().collect();
    let r: Option<String> = s.chars().map(|c| from.find(c).map(|i| to[i])).collect();
    r.unwrap_or_else(|| format!("{}({s})", if up { "^" } else { "_" }))
}
pub fn tex(s: &str) -> String {
    const SYM: &str = "alpha α beta β gamma γ delta δ Delta Δ epsilon ε theta θ lambda λ mu μ nu ν pi π rho ρ sigma σ Sigma Σ tau τ phi φ psi ψ omega ω Omega Ω sum Σ prod Π int ∫ oint ∮ infty ∞ times × div ÷ cdot · pm ± leq ≤ le ≤ geq ≥ ge ≥ neq ≠ approx ≈ equiv ≡ propto ∝ to → rightarrow → Rightarrow ⇒ leftarrow ← partial ∂ nabla ∇ in ∈ forall ∀ exists ∃ cup ∪ cap ∩ degree ° hbar ℏ";
    let table: Vec<&str> = SYM.split(' ').collect();
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut out) = (0, String::new());
    while i < c.len() {
        let x = c[i]; i += 1;
        match x {
            '^' | '_' => { let g = group(&c, &mut i); out += &script(&tex(&g), x == '^'); }
            '\\' => {
                let start = i;
                while i < c.len() && c[i].is_ascii_alphabetic() { i += 1; }
                let w: String = c[start..i].iter().collect();
                match w.as_str() {
                    "frac" => { let a = tex(&group(&c, &mut i)); let b = tex(&group(&c, &mut i)); let p = |t: String| if t.chars().count() > 1 { format!("({t})") } else { t }; out += &format!("{}/{}", p(a), p(b)); }
                    "sqrt" => out += &format!("√({})", tex(&group(&c, &mut i))),
                    "text" | "mathrm" => out += &group(&c, &mut i),
                    "left" | "right" => {}
                    "" => if i < c.len() { out.push(c[i]); i += 1; },
                    _ => out += table.chunks(2).find(|p| p[0] == w).map_or(w.as_str(), |p| p[1]),
                }
            }
            '{' | '}' => {}
            _ => out.push(x),
        }
    }
    out
}
fn load(path: &PathBuf, width: u16) -> Option<Pic> {
    let img = image::open(path).ok()?.thumbnail(width.max(4) as u32, 32).to_rgba8();
    let px = |x, y| { if y >= img.height() { return Color::Reset; } let p = img.get_pixel(x, y).0; let a = p[3] as u16; let m = |v: u8| ((v as u16 * a + 255 * (255 - a)) / 255) as u8; Color::Rgb { r: m(p[0]), g: m(p[1]), b: m(p[2]) } };
    Some((0..img.height()).step_by(2).map(|y| (0..img.width()).map(|x| (px(x, y), px(x, y + 1))).collect()).collect())
}

impl Editor {
    pub fn new(path: PathBuf, files: PathBuf) -> io::Result<Self> {
        let text = match fs::read_to_string(&path) { Ok(t) => t, Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(), Err(e) => return Err(e) };
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        if lines.is_empty() { lines.push(String::new()); }
        Ok(Editor { path, files, lines, row: 0, col: 0, top: 0, off: 0, view: 0, pscroll: 0, ask: None, undo: vec![], tools: vec![], pics: HashMap::new(), area: (0, 0), msg: "Ctrl+S save, Esc save and close, F2 change view".into() })
    }
    fn save(&mut self) -> bool {
        match fs::write(&self.path, self.lines.join("\n") + "\n") { Ok(_) => { self.msg = "Saved".into(); true } Err(e) => { self.msg = format!("Save failed: {e}"); false } }
    }
    fn mark(&mut self) { if self.undo.len() > 200 { self.undo.remove(0); } self.undo.push((self.lines.clone(), self.row, self.col)); }
    fn insert(&mut self, s: &str) {
        for ch in s.chars() {
            let i = at(&self.lines[self.row], self.col);
            if ch == '\n' { let rest = self.lines[self.row].split_off(i); self.row += 1; self.lines.insert(self.row, rest); self.col = 0; }
            else if ch == '\t' { self.lines[self.row].insert_str(i, "  "); self.col += 2; }
            else if !ch.is_control() { self.lines[self.row].insert(i, ch); self.col += 1; }
        }
    }
    fn block(&mut self, s: &str) { if !self.lines[self.row].is_empty() { self.col = self.lines[self.row].chars().count(); self.insert("\n"); } self.insert(s); }
    fn tool(&mut self, n: usize) -> bool {
        if n > 1 && n < 11 { self.mark(); }
        match TOOLS[n] {
            "Save" => { self.save(); }
            "Close" => return self.save(),
            "H" => { let l = &mut self.lines[self.row]; if l.starts_with("###") { *l = l.trim_start_matches('#').trim_start().into(); } else if l.starts_with('#') { l.insert(0, '#'); } else { l.insert_str(0, "# "); } self.col = self.lines[self.row].chars().count(); }
            "Bold" => { self.insert("****"); self.col -= 2; }
            "Italic" => { self.insert("**"); self.col -= 1; }
            "List" => self.block("- "),
            "Todo" => self.block("- [ ] "),
            "Code" => { self.block("```\n\n```"); self.row -= 1; self.col = 0; }
            "Table" => self.block("| Column | Column |\n|--------|--------|\n|        |        |\n"),
            "Picture" => self.ask = Some(("Picture file path (type, paste or drag it here)", String::new())),
            "Formula" => self.ask = Some(("LaTeX, e.g. E = mc^2 or \\frac{a}{b}", String::new())),
            "Undo" => if let Some(u) = self.undo.pop() { (self.lines, self.row, self.col) = u; },
            _ => self.view = (self.view + 1) % 3,
        }
        false
    }
    fn answer(&mut self, kind: &str, v: String) {
        if v.trim().is_empty() { return; }
        self.mark();
        if !kind.starts_with("Picture") { self.block(&format!("$${}$$\n", v.trim())); return; }
        let mut p = v.trim().trim_matches(|c| c == '\'' || c == '"').to_string();
        if !cfg!(windows) { p = p.replace("\\ ", " "); }
        if let Some(rest) = p.strip_prefix("~/") { p = format!("{}/{rest}", std::env::var("HOME").unwrap_or_default()); }
        if image::open(&p).is_err() { self.msg = "Not a readable PNG, JPG, GIF or WebP file".into(); return; }
        let base: String = PathBuf::from(&p).file_name().unwrap_or_default().to_string_lossy().chars().map(|c| if c.is_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
        let name = format!("{}-{base}", chrono::Local::now().timestamp_millis());
        match fs::copy(&p, self.files.join(&name)) { Ok(_) => self.block(&format!("![{base}](../files/{name})\n")), Err(e) => self.msg = format!("Copy failed: {e}") }
    }
    pub fn paste(&mut self, s: &str) {
        match &mut self.ask { Some(a) => a.1 += s.trim_end(), None => { self.mark(); self.insert(&s.replace("\r\n", "\n").replace('\r', "\n")); } }
    }
    pub fn key(&mut self, k: KeyEvent) -> bool {
        if let Some((kind, mut buf)) = self.ask.take() {
            match k.code { KeyCode::Esc => {} KeyCode::Enter => self.answer(kind, buf), code => { if code == KeyCode::Backspace { buf.pop(); } else if let KeyCode::Char(c) = code { buf.push(c); } self.ask = Some((kind, buf)); } }
            return false;
        }
        if k.modifiers.contains(KeyModifiers::CONTROL) && !k.modifiers.contains(KeyModifiers::ALT) {
            return match k.code { KeyCode::Char('s') => self.tool(0), KeyCode::Char('b') => self.tool(3), KeyCode::Char('z') => self.tool(11), _ => false };
        }
        let len = self.lines[self.row].chars().count();
        match k.code {
            KeyCode::Esc => return self.save(),
            KeyCode::F(2) => self.view = (self.view + 1) % 3,
            KeyCode::Up => self.row = self.row.saturating_sub(1),
            KeyCode::Down => self.row = (self.row + 1).min(self.lines.len() - 1),
            KeyCode::PageUp => self.row = self.row.saturating_sub(15),
            KeyCode::PageDown => self.row = (self.row + 15).min(self.lines.len() - 1),
            KeyCode::Home => self.col = 0,
            KeyCode::End => self.col = len,
            KeyCode::Left => if self.col > 0 { self.col -= 1 } else if self.row > 0 { self.row -= 1; self.col = usize::MAX },
            KeyCode::Right => if self.col < len { self.col += 1 } else if self.row + 1 < self.lines.len() { self.row += 1; self.col = 0 },
            KeyCode::Enter => {
                self.mark();
                let l = &self.lines[self.row];
                let pre = if l.starts_with("- [") { "- [ ] " } else if l.starts_with("- ") { "- " } else { "" };
                if !pre.is_empty() && l.trim_end() == pre.trim_end() { self.lines[self.row].clear(); self.col = 0; } else { self.insert("\n"); self.insert(pre); }
            }
            KeyCode::Backspace | KeyCode::Delete => {
                self.mark();
                if k.code == KeyCode::Delete { if self.col < len { let i = at(&self.lines[self.row], self.col); self.lines[self.row].remove(i); } else if self.row + 1 < self.lines.len() { let n = self.lines.remove(self.row + 1); self.lines[self.row] += &n; } }
                else if self.col > 0 { self.col -= 1; let i = at(&self.lines[self.row], self.col); self.lines[self.row].remove(i); }
                else if self.row > 0 { let l = self.lines.remove(self.row); self.row -= 1; self.col = self.lines[self.row].chars().count(); self.lines[self.row] += &l; }
            }
            KeyCode::Tab => { self.mark(); self.insert("\t"); }
            KeyCode::Char(c) => { if c == ' ' || self.undo.is_empty() { self.mark(); } self.insert(&c.to_string()); }
            _ => {}
        }
        self.col = self.col.min(self.lines[self.row].chars().count());
        false
    }
    pub fn click(&mut self, x: u16, y: u16) -> bool {
        if let Some(t) = self.tools.iter().find(|t| t.1 == y && x >= t.0 && x < t.0 + TOOLS[t.2].len() as u16 + 2).map(|t| t.2) { self.ask = None; return self.tool(t); }
        if self.view != 2 && y >= 3 && x < self.area.0 && self.ask.is_none() {
            self.row = (self.top + (y - 3) as usize).min(self.lines.len() - 1);
            self.col = (self.off + x.saturating_sub(1) as usize).min(self.lines[self.row].chars().count());
        }
        false
    }
    pub fn scroll(&mut self, down: bool, x: u16) {
        if self.view == 2 || x > self.area.0 { self.pscroll = if down { self.pscroll + 3 } else { self.pscroll.saturating_sub(3) }; }
        else { self.row = if down { (self.row + 3).min(self.lines.len() - 1) } else { self.row.saturating_sub(3) }; self.col = self.col.min(self.lines[self.row].chars().count()); }
    }
    // rendered preview: each entry is either styled text or one row of a picture
    fn render(&mut self, w: u16, t: Theme) -> Vec<Result<(String, Color), Vec<(Color, Color)>>> {
        let mut out = vec![];
        let mut code = false;
        for l in &self.lines {
            if l.starts_with("```") { code = !code; continue; }
            if code { out.push(Ok((format!("  {l}"), t.warn))); continue; }
            if let Some((_, rest)) = l.split_once("](../files/") {
                let name = rest.split(')').next().unwrap_or("").to_string();
                let path = self.files.join(&name);
                let pic = self.pics.entry((name.clone(), w)).or_insert_with(|| load(&path, w).unwrap_or_default());
                if !pic.is_empty() { out.extend(pic.iter().cloned().map(Err)); continue; }
            }
            let (text, color) = if let Some(f) = l.trim().strip_prefix("$$") {
                (format!("{:^1$}", tex(f.trim_end_matches('$')), w as usize), t.accent)
            } else if l.starts_with('#') {
                (l.trim_start_matches('#').trim().to_uppercase(), t.accent)
            } else {
                let l = l.replacen("- [ ] ", "☐ ", 1).replacen("- [x] ", "☑ ", 1).replacen("- ", "• ", 1).replace("**", "").replace('`', "");
                let mut parts = l.split('$').enumerate().map(|(i, p)| if i % 2 == 1 { tex(p) } else { p.to_string() }).collect::<String>();
                if parts.starts_with('>') { parts.replace_range(0..1, "▌"); }
                (parts, t.fg)
            };
            let chars: Vec<char> = text.chars().collect();
            if chars.is_empty() { out.push(Ok((String::new(), color))); }
            for c in chars.chunks(w.max(1) as usize) { out.push(Ok((c.iter().collect(), color))); }
        }
        out
    }
    pub fn draw(&mut self, o: &mut io::Stdout, w: u16, h: u16, t: Theme, clock: &str) -> io::Result<()> {
        queue!(o, crossterm::terminal::BeginSynchronizedUpdate)?;
        for y in 0..h { put(o, 0, y, w, "", t.fg, t.bg)?; }
        let (mut x, mut y) = (0, 0);
        self.tools.clear();
        put(o, 0, 0, w, "", t.fg, t.bar)?; put(o, 0, 1, w, "", t.fg, t.bar)?;
        for (i, name) in TOOLS.iter().enumerate() {
            let n = name.len() as u16 + 2;
            if x + n > w { x = 0; y = 1; }
            put(o, x, y, n, &format!("[{name}]"), t.accent, t.bar)?;
            self.tools.push((x, y, i));
            x += n + 1;
        }
        let view = if self.view == 0 && w < 90 { 1 } else { self.view };
        let ew = match view { 0 => w / 2, 1 => w, _ => 0 };
        self.area = (ew, h);
        put(o, 1, 2, w - 1, clock, t.warn, t.bg)?;
        let rows = h.saturating_sub(4) as usize;
        self.top = self.top.min(self.row).max((self.row + 1).saturating_sub(rows));
        let tw = ew.saturating_sub(2) as usize;
        self.off = self.off.min(self.col).max((self.col + 1).saturating_sub(tw.max(1)));
        if view != 2 {
            for (i, l) in self.lines.iter().skip(self.top).take(rows).enumerate() { put(o, 1, 3 + i as u16, tw as u16, &l.chars().skip(self.off).collect::<String>(), t.fg, t.bg)?; }
        }
        if view != 1 {
            let px = if view == 0 { ew + 1 } else { 1 };
            let pw = w.saturating_sub(px + 1);
            let r = self.render(pw, t);
            self.pscroll = self.pscroll.min(r.len().saturating_sub(rows));
            for y in 3..h - 1 { if view == 0 { put(o, ew, y, 1, "│", t.bar, t.bg)?; } }
            for (i, line) in r.iter().skip(self.pscroll).take(rows).enumerate() {
                let y = 3 + i as u16;
                match line {
                    Ok((s, c)) => put(o, px, y, pw, s, *c, t.bg)?,
                    Err(cells) => for (j, (a, b)) in cells.iter().take(pw as usize).enumerate() {
                        let under = if *b == Color::Reset { t.bg } else { *b };
                        queue!(o, cursor::MoveTo(px + j as u16, y), SetForegroundColor(*a), SetBackgroundColor(under), Print('▀'))?;
                    },
                }
            }
        }
        put(o, 0, h - 1, w, &self.msg, t.fg, t.bar)?;
        if let Some((title, buf)) = &self.ask {
            put(o, 2, 4, w - 4, title, t.bg, t.accent)?;
            let skip = buf.chars().count().saturating_sub(w as usize - 6);
            put(o, 2, 5, w - 4, &format!("{}_", buf.chars().skip(skip).collect::<String>()), t.fg, t.sel)?;
        } else if view != 2 {
            let ch = self.lines[self.row].chars().nth(self.col).unwrap_or(' ');
            put(o, 1 + (self.col - self.off) as u16, 3 + (self.row - self.top) as u16, 1, &ch.to_string(), t.bg, t.fg)?;
        }
        queue!(o, crossterm::terminal::EndSynchronizedUpdate)?;
        o.flush()
    }
}
