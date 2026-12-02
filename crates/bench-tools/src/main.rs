//! Judge tooling. Never linked into the product binary.
//!
//! - `strip <in> <out>`: remove structure tree and marked content.
//! - `truth <in> [out.json]`: structure ground truth from a tagged PDF (role, text, page).
//! - `compare <expected.json> <actual.json>`: role F1, order tau, exact sequence.

use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::Object;
use pagetree_pdfobj::read::read_structure;
use pagetree_pdfobj::writer;
use std::collections::HashMap;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!(
        "usage: pagetree-bench strip <in.pdf> <out.pdf> | truth <in.pdf> [out.json] | compare <a.json> <b.json>"
    );
    std::process::exit(2)
}

fn load(path: &str) -> Document {
    let bytes = std::fs::read(path).unwrap_or_else(|e| {
        eprintln!("cannot read {path}: {e}");
        std::process::exit(2);
    });
    Document::load(&bytes).unwrap_or_else(|e| {
        eprintln!("cannot parse {path}: {e:?}");
        std::process::exit(2);
    })
}

fn strip(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        usage();
    }
    let mut doc = load(&args[0]);
    match pagetree_pdfobj::strip::strip(&mut doc) {
        Ok(_) => {
            let out = writer::write(&doc, &doc.version.clone());
            std::fs::write(&args[1], out).unwrap();
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("strip failed: {e}");
            ExitCode::from(1)
        }
    }
}

fn page_texts(doc: &Document, page: u32) -> HashMap<u32, String> {
    pagetree_pdftext::mcid_texts(doc, page)
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn parent_tree_map(doc: &Document) -> HashMap<(u32, u32), u32> {
    let mut map = HashMap::new();
    let Some(root_ref) = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref()) else {
        return map;
    };
    let Some(root) = doc.get(root_ref).and_then(|o| o.as_dict()) else {
        return map;
    };
    let nums: Vec<Object> = root
        .get("ParentTree")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("Nums"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .cloned()
        .unwrap_or_default();
    // key -> array of struct elem refs
    let mut by_key: HashMap<i64, Vec<u32>> = HashMap::new();
    let mut i = 0;
    while i + 1 < nums.len() {
        let key = match doc.resolve(&nums[i]) {
            Object::Int(k) => *k,
            _ => {
                i += 2;
                continue;
            }
        };
        if let Object::Array(arr) = doc.resolve(&nums[i + 1]) {
            let entry = by_key.entry(key).or_default();
            for o in arr {
                if let Some(r) = o.as_ref() {
                    entry.push(r);
                }
            }
        }
        i += 2;
    }
    for (page_index, p) in doc.pages().iter().enumerate() {
        let Some(pd) = doc.get(*p).and_then(|o| o.as_dict()) else {
            continue;
        };
        let Some(key) = pd
            .get("StructParents")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_i64())
        else {
            continue;
        };
        if let Some(arr) = by_key.get(&key) {
            for (mcid, elem) in arr.iter().enumerate() {
                if *elem != 0 {
                    map.insert((*elem, mcid as u32), page_index as u32);
                }
            }
        }
    }
    map
}

fn truth(args: &[String]) -> ExitCode {
    if args.is_empty() {
        usage();
    }
    let doc = load(&args[0]);
    let Some(_tree) = read_structure(&doc) else {
        eprintln!("no structure tree");
        return ExitCode::from(1);
    };
    let parent = parent_tree_map(&doc);
    let mut role_map: HashMap<String, String> = HashMap::new();
    if let Some(root_ref) = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref())
        && let Some(root) = doc.get(root_ref).and_then(|o| o.as_dict())
        && let Some(rm) = root
            .get("RoleMap")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
    {
        for (k, v) in rm.iter() {
            if let Some(n) = v.as_name() {
                role_map.insert(
                    String::from_utf8_lossy(k).into_owned(),
                    String::from_utf8_lossy(n).into_owned(),
                );
            }
        }
    }
    let mut texts: HashMap<u32, HashMap<u32, String>> = HashMap::new();
    for i in 0..doc.pages().len() as u32 {
        texts.insert(i, page_texts(&doc, i));
    }
    let mut leaves: Vec<serde_json::Value> = Vec::new();
    fn walk(
        doc: &Document,
        elem: u32,
        parent: &HashMap<(u32, u32), u32>,
        texts: &HashMap<u32, HashMap<u32, String>>,
        role_map: &HashMap<String, String>,
        leaves: &mut Vec<serde_json::Value>,
        depth: usize,
    ) {
        if depth > 64 {
            return;
        }
        let Some(d) = doc.get(elem).and_then(|o| o.as_dict()) else {
            return;
        };
        let raw_role = d
            .name("S")
            .map(|n| String::from_utf8_lossy(n).into_owned())
            .unwrap_or_default();
        let role = role_map.get(&raw_role).cloned().unwrap_or(raw_role);
        let Some(k) = d.get("K") else { return };
        let items: Vec<Object> = match k {
            Object::Array(a) => a.clone(),
            other => vec![other.clone()],
        };
        let mut mcids: Vec<(u32, u32)> = Vec::new(); // (page, mcid)
        for it in &items {
            match it {
                Object::Int(m) => {
                    if let Some(page) = parent.get(&(elem, *m as u32)) {
                        mcids.push((*page, *m as u32));
                    }
                }
                Object::Ref(r) => {
                    let is_elem = doc
                        .get(*r)
                        .and_then(|o| o.as_dict())
                        .is_some_and(|d| d.name("S").is_some());
                    if is_elem {
                        walk(doc, *r, parent, texts, role_map, leaves, depth + 1);
                    }
                }
                _ => {}
            }
        }
        if !mcids.is_empty() {
            let mut text = String::new();
            for (page, m) in &mcids {
                if let Some(t) = texts.get(page).and_then(|by_mcid| by_mcid.get(m)) {
                    if !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(t);
                }
            }
            if !text.trim().is_empty() {
                leaves.push(serde_json::json!({
                    "role": role,
                    "text": text.split_whitespace().collect::<Vec<_>>().join(" "),
                    "page": mcids.first().map(|(p, _)| *p).unwrap_or(0),
                }));
            }
        }
    }
    if let Some(root_ref) = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref())
        && let Some(root) = doc.get(root_ref).and_then(|o| o.as_dict())
        && let Some(k) = root.get("K")
    {
        let items: Vec<Object> = match k {
            Object::Array(a) => a.clone(),
            other => vec![other.clone()],
        };
        for it in &items {
            if let Object::Ref(r) = it {
                let is_elem = doc
                    .get(*r)
                    .and_then(|o| o.as_dict())
                    .is_some_and(|d| d.name("S").is_some());
                if is_elem {
                    walk(&doc, *r, &parent, &texts, &role_map, &mut leaves, 0);
                }
            }
        }
    }
    let out = serde_json::json!({"pages": doc.pages().len(), "leaves": leaves});
    let s = serde_json::to_string_pretty(&out).unwrap();
    match args.get(1) {
        Some(path) => std::fs::write(path, s).unwrap(),
        None => println!("{s}"),
    }
    ExitCode::SUCCESS
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn texts_match(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let n = a.len().min(b.len());
    n >= 20 && (a.starts_with(b) || b.starts_with(a))
}

fn compare(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        usage();
    }
    let a: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&args[0]).unwrap()).unwrap();
    let b: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let la = a["leaves"].as_array().cloned().unwrap_or_default();
    let lb = b["leaves"].as_array().cloned().unwrap_or_default();
    let role = |v: &serde_json::Value| v["role"].as_str().unwrap_or("").to_string();
    let text = |v: &serde_json::Value| norm(v["text"].as_str().unwrap_or(""));
    // Judge recall of the publisher's asserted structure: every expected leaf should be
    // rebuilt with the same role, in order. Extra rebuilt leaves are not penalised.
    let mut used = vec![false; lb.len()];
    let mut positions: Vec<usize> = Vec::new();
    let mut role_ok = 0usize;
    for e in &la {
        let et = text(e);
        if et.is_empty() {
            continue;
        }
        let found = lb
            .iter()
            .enumerate()
            .find(|(i, x)| !used[*i] && texts_match(&text(x), &et));
        if let Some((i, x)) = found {
            used[i] = true;
            positions.push(i);
            if role(x) == role(e) {
                role_ok += 1;
            }
        }
    }
    let expected = la.iter().filter(|x| !text(x).is_empty()).count();
    let matched = positions.len();
    let role_acc = if expected == 0 {
        0.0
    } else {
        role_ok as f64 / expected as f64
    };
    let coverage = if expected == 0 {
        0.0
    } else {
        matched as f64 / expected as f64
    };
    let mut conc = 0u64;
    let mut disc = 0u64;
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            if positions[i] < positions[j] {
                conc += 1;
            } else {
                disc += 1;
            }
        }
    }
    let tau = if conc + disc == 0 {
        1.0
    } else {
        (conc as f64 - disc as f64) / (conc + disc) as f64
    };
    let ordered = positions.windows(2).all(|w| w[0] < w[1]);
    let exact = expected > 0 && matched == expected && role_ok == expected && ordered;
    println!(
        "{}",
        serde_json::json!({
            "role_acc": (role_acc * 10000.0).round() / 10000.0,
            "coverage": (coverage * 10000.0).round() / 10000.0,
            "order_tau": (tau * 10000.0).round() / 10000.0,
            "exact": exact,
            "leaves_expected": expected,
            "leaves_actual": lb.len(),
        })
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args[0].as_str() {
        "strip" => strip(&args[1..]),
        "truth" => truth(&args[1..]),
        "compare" => compare(&args[1..]),
        _ => usage(),
    }
}
