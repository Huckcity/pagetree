//! Finding a font program for a font that is not embedded.

use super::truetype::{TtFont, u16_at};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
static BUNDLED_SANS: &[u8] = include_bytes!("../../fonts/LiberationSans-Regular.ttf");
/// The browser build only uses fonts the page supplies ([`supply`]).
#[cfg(target_arch = "wasm32")]
static BUNDLED_SANS: &[u8] = &[];

static SUPPLIED: Mutex<BTreeMap<String, Arc<Vec<u8>>>> = Mutex::new(BTreeMap::new());

/// Hand over a font file by its file stem, such as `LiberationSerif-Bold`.
pub fn supply(stem: &str, data: Vec<u8>) {
    SUPPLIED
        .lock()
        .unwrap()
        .insert(stem.to_string(), Arc::new(data));
}

/// The Liberation font drawn to the same widths as a Standard-14 font, or as the Arial, Times New
/// Roman or Courier New that shares its name in [`super::encoding::std14_name`].
pub fn width_match(std_name: &str) -> Option<&'static str> {
    Some(match std_name {
        "Helvetica" => "LiberationSans-Regular",
        "Helvetica-Bold" => "LiberationSans-Bold",
        "Helvetica-Oblique" => "LiberationSans-Italic",
        "Helvetica-BoldOblique" => "LiberationSans-BoldItalic",
        "Times-Roman" => "LiberationSerif-Regular",
        "Times-Bold" => "LiberationSerif-Bold",
        "Times-Italic" => "LiberationSerif-Italic",
        "Times-BoldItalic" => "LiberationSerif-BoldItalic",
        "Courier" => "LiberationMono-Regular",
        "Courier-Bold" => "LiberationMono-Bold",
        "Courier-Oblique" => "LiberationMono-Italic",
        "Courier-BoldOblique" => "LiberationMono-BoldItalic",
        _ => return None,
    })
}

pub fn supplied(stem: &str) -> Option<FontProgram> {
    let data = SUPPLIED.lock().unwrap().get(stem)?.clone();
    Some(FontProgram {
        data,
        origin: stem.to_string(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Sans,
    Serif,
    Mono,
    Symbol,
    Dingbats,
}

/// A loaded font program.
#[derive(Clone)]
pub struct FontProgram {
    pub data: Arc<Vec<u8>>,
    pub origin: String,
}

impl FontProgram {
    pub fn tt(&self) -> Option<TtFont<'_>> {
        TtFont::parse(&self.data)
    }
}

/// Bundled fallback font (used when no matching system font is installed).
pub fn bundled() -> FontProgram {
    FontProgram {
        data: Arc::new(BUNDLED_SANS.to_vec()),
        origin: "bundled Liberation Sans".into(),
    }
}

/// Fonts found in directories, by normalised name.
#[derive(Default)]
struct Index {
    by_name: HashMap<String, PathBuf>,
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn name_strings(f: &TtFont) -> Vec<(u16, String)> {
    let mut out = Vec::new();
    let Some(t) = f.table(b"name") else {
        return out;
    };
    let count = u16_at(t, 2).unwrap_or(0) as usize;
    let so = u16_at(t, 4).unwrap_or(0) as usize;
    for i in 0..count {
        let r = 6 + i * 12;
        let (Some(pid), Some(nid), Some(len), Some(off)) = (
            u16_at(t, r),
            u16_at(t, r + 6),
            u16_at(t, r + 8),
            u16_at(t, r + 10),
        ) else {
            break;
        };
        if !matches!(nid, 1 | 2 | 4 | 6) {
            continue;
        }
        let Some(raw) = t.get(so + off as usize..so + off as usize + len as usize) else {
            continue;
        };
        let s = if pid == 3 || pid == 0 {
            let u: Vec<u16> = raw
                .chunks(2)
                .filter(|c| c.len() == 2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&u)
        } else {
            String::from_utf8_lossy(raw).into_owned()
        };
        out.push((nid, s));
    }
    out
}

fn scan_dir(dir: &Path, idx: &mut Index, depth: usize) {
    if depth > 6 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            scan_dir(&p, idx, depth + 1);
            continue;
        }
        let ext = p
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "ttf" {
            continue;
        }
        let Ok(data) = std::fs::read(&p) else {
            continue;
        };
        let Some(f) = TtFont::parse(&data) else {
            continue;
        };
        if !f.has_glyf() {
            continue;
        }
        let names = name_strings(&f);
        let fam = names
            .iter()
            .find(|(n, _)| *n == 1)
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        let sub = names
            .iter()
            .find(|(n, _)| *n == 2)
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        for (nid, s) in &names {
            if *nid == 6 || *nid == 4 {
                idx.by_name.entry(norm(s)).or_insert_with(|| p.clone());
            }
        }
        idx.by_name
            .entry(norm(&format!("{fam}{sub}")))
            .or_insert_with(|| p.clone());
        if sub.eq_ignore_ascii_case("regular") {
            idx.by_name.entry(norm(&fam)).or_insert_with(|| p.clone());
        }
    }
}

fn system_dirs() -> Vec<PathBuf> {
    let mut v = vec![
        PathBuf::from("/usr/share/fonts"),
        PathBuf::from("/usr/local/share/fonts"),
        PathBuf::from("/Library/Fonts"),
        PathBuf::from("/System/Library/Fonts"),
        PathBuf::from("C:\\Windows\\Fonts"),
    ];
    if let Some(h) = std::env::var_os("HOME") {
        let h = PathBuf::from(h);
        v.push(h.join(".fonts"));
        v.push(h.join(".local/share/fonts"));
        v.push(h.join("Library/Fonts"));
    }
    if let Some(w) = std::env::var_os("LOCALAPPDATA") {
        v.push(PathBuf::from(w).join("Microsoft\\Windows\\Fonts"));
    }
    v
}

static INDEX: OnceLock<Mutex<HashMap<Vec<PathBuf>, Arc<Index>>>> = OnceLock::new();
static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<Vec<u8>>>>> = OnceLock::new();

fn index_for(dirs: &[PathBuf]) -> Arc<Index> {
    let m = INDEX.get_or_init(|| Mutex::new(HashMap::new()));
    let mut g = m.lock().unwrap();
    if let Some(i) = g.get(dirs) {
        return i.clone();
    }
    let mut idx = Index::default();
    for d in dirs {
        scan_dir(d, &mut idx, 0);
    }
    let a = Arc::new(idx);
    g.insert(dirs.to_vec(), a.clone());
    a
}

fn load(p: &Path) -> Option<Arc<Vec<u8>>> {
    let m = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut g = m.lock().unwrap();
    if let Some(d) = g.get(p) {
        return Some(d.clone());
    }
    let d = Arc::new(std::fs::read(p).ok()?);
    g.insert(p.to_path_buf(), d.clone());
    Some(d)
}

fn lookup_keys(idx: &Index, keys: &[String]) -> Option<FontProgram> {
    for k in keys {
        if let Some(p) = idx.by_name.get(k)
            && let Some(d) = load(p)
        {
            return Some(FontProgram {
                data: d,
                origin: p.display().to_string(),
            });
        }
    }
    None
}

/// Look a font up by its PDF name in the given directories (and the system's).
pub fn find_named(name: &str, dirs: &[PathBuf], system: bool) -> Option<FontProgram> {
    let mut all = dirs.to_vec();
    if system {
        all.extend(system_dirs());
    }
    if all.is_empty() {
        return None;
    }
    let idx = index_for(&all);
    let base = super::encoding::strip_subset(name);
    let mut keys = vec![norm(base)];
    // "Arial,Bold" -> "Arial Bold"; "ArialMT" -> "Arial"
    let alt = base.replace(',', " ");
    keys.push(norm(&alt));
    let trimmed = base.trim_end_matches("MT").trim_end_matches("PS");
    keys.push(norm(trimmed));
    lookup_keys(&idx, &keys)
}

/// Look up a URW Base-35 OpenType CFF table matching a Standard-14 font name.
///
/// Poppler maps unembedded Standard-14 aliases without a `/FontFamily` descriptor entry
/// (e.g. `TimesNewRomanPSMT`, `ArialMT`, `Helvetica`, `Courier`) to the URW Base-35 OTF fonts;
/// embedding their CFF program directly preserves near-exact pixel rendering (SSIM >= 0.999).
pub fn find_urw_base14_cff(std_name: &str) -> Option<(Vec<u8>, String)> {
    let filename = match std_name {
        "Times-Roman" => "NimbusRoman-Regular.otf",
        "Times-Bold" => "NimbusRoman-Bold.otf",
        "Times-Italic" => "NimbusRoman-Italic.otf",
        "Times-BoldItalic" => "NimbusRoman-BoldItalic.otf",
        "Helvetica" => "NimbusSans-Regular.otf",
        "Helvetica-Bold" => "NimbusSans-Bold.otf",
        "Helvetica-Oblique" => "NimbusSans-Italic.otf",
        "Helvetica-BoldOblique" => "NimbusSans-BoldItalic.otf",
        "Courier" => "NimbusMonoPS-Regular.otf",
        "Courier-Bold" => "NimbusMonoPS-Bold.otf",
        "Courier-Oblique" => "NimbusMonoPS-Italic.otf",
        "Courier-BoldOblique" => "NimbusMonoPS-BoldItalic.otf",
        "Symbol" => "StandardSymbolsPS.otf",
        "ZapfDingbats" => "D050000L.otf",
        _ => return None,
    };
    const URW_DIRS: &[&str] = &[
        "/usr/share/fonts/urw-base35",
        "/usr/share/fonts/opentype/urw-base35",
        "/usr/local/share/fonts/urw-base35",
    ];
    for dir in URW_DIRS {
        let path = Path::new(dir).join(filename);
        if let Some(raw) = load(&path)
            && let Some(tt) = TtFont::parse(&raw)
            && let Some(cff_table) = tt.table(b"CFF ")
            && let Some(parsed) = super::cff::Cff::parse(cff_table)
            && !parsed.is_cid()
        {
            return Some((cff_table.to_vec(), path.display().to_string()));
        }
    }
    None
}

/// Look up a metric-compatible system substitute for a font family and weight/style,
/// falling back to the bundled Liberation Sans regular font.
pub fn find_family(
    name: &str,
    family: Family,
    bold: bool,
    italic: bool,
    dirs: &[PathBuf],
    system: bool,
) -> FontProgram {
    let mut all = dirs.to_vec();
    if system {
        all.extend(system_dirs());
    }
    if !all.is_empty() {
        let idx = index_for(&all);
        let lname = norm(super::encoding::strip_subset(name));
        let suffixes: &[&str] = match (bold, italic) {
            (true, true) => &["bolditalic", "boldoblique", "bold", "regular", ""],
            (true, false) => &["bold", "regular", ""],
            (false, true) => &["italic", "oblique", "regular", ""],
            (false, false) => &["regular", ""],
        };
        let mut prefixes: Vec<&str> = Vec::new();
        if lname.starts_with("calibri") {
            prefixes.push("carlito");
        } else if lname.starts_with("cambria") {
            prefixes.push("caladea");
        }
        match family {
            Family::Sans => {
                if lname.starts_with("arial") || lname.starts_with("helvetica") {
                    prefixes.extend(["liberationsans", "carlito", "dejavusans", "notosans"]);
                } else {
                    prefixes.extend(["notosans", "liberationsans", "carlito", "dejavusans"]);
                }
            }
            Family::Serif => {
                prefixes.extend(["liberationserif", "caladea", "dejavuserif", "notoserif"])
            }
            Family::Mono => prefixes.extend(["liberationmono", "dejavusansmono", "notosansmono"]),
            Family::Symbol => {
                prefixes.extend(["symbola", "notosansmath", "dejavusans", "liberationsans"])
            }
            Family::Dingbats => prefixes.extend([
                "notosanssymbols2",
                "symbola",
                "dejavusans",
                "liberationsans",
            ]),
        }
        let mut keys = Vec::new();
        for pfx in prefixes {
            for suf in suffixes {
                keys.push(format!("{pfx}{suf}"));
            }
        }
        if let Some(p) = lookup_keys(&idx, &keys)
            && p.tt().is_some_and(|t| t.has_glyf())
        {
            return p;
        }
    }
    bundled()
}
