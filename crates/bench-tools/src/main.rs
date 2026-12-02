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

fn collect_parent_tree(
    doc: &Document,
    node: &pagetree_pdfobj::object::Dict,
    by_key: &mut HashMap<i64, Vec<u32>>,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    if let Some(nums) = node
        .get("Nums")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    {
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
                    // Preserve exact MCID indexing even when null entries occupy artifact slots.
                    entry.push(o.as_ref().unwrap_or(0));
                }
            }
            i += 2;
        }
    }
    if let Some(kids) = node
        .get("Kids")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    {
        for kid in kids {
            if let Some(d) = doc.resolve(kid).as_dict() {
                collect_parent_tree(doc, d, by_key, depth + 1);
            }
        }
    }
}

fn parent_tree_map(doc: &Document) -> HashMap<(u32, u32), u32> {
    let mut map = HashMap::new();
    let Some(root_ref) = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref()) else {
        return map;
    };
    let Some(root) = doc.get(root_ref).and_then(|o| o.as_dict()) else {
        return map;
    };
    let mut by_key: HashMap<i64, Vec<u32>> = HashMap::new();
    if let Some(pt) = root
        .get("ParentTree")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    {
        collect_parent_tree(doc, pt, &mut by_key, 0);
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

fn resolve_role(role_map: &HashMap<String, String>, raw: &str) -> String {
    let mut cur = raw.to_string();
    for _ in 0..16 {
        match role_map.get(&cur) {
            Some(next) if next != &cur => cur = next.clone(),
            _ => break,
        }
    }
    cur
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
    let page_by_obj: HashMap<u32, u32> = doc
        .pages()
        .iter()
        .enumerate()
        .map(|(i, &p)| (p, i as u32))
        .collect();
    let mut role_map: HashMap<String, String> = HashMap::new();
    if let Some(root_ref) = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref())
        && let Some(root) = doc.get(root_ref).and_then(|o| o.as_dict())
        && let Some(rm) = root
            .get("RoleMap")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
    {
        for (k, v) in rm.iter() {
            if let Some(n) = doc.resolve(v).as_name() {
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
    #[allow(clippy::too_many_arguments)]
    fn walk(
        doc: &Document,
        elem: u32,
        inherited_page: Option<u32>,
        parent: &HashMap<(u32, u32), u32>,
        page_by_obj: &HashMap<u32, u32>,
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
        let own_page = d
            .get("Pg")
            .and_then(|o| o.as_ref())
            .and_then(|r| page_by_obj.get(&r).copied())
            .or(inherited_page);
        let raw_role = d
            .name("S")
            .map(|n| String::from_utf8_lossy(n).into_owned())
            .unwrap_or_default();
        let role = resolve_role(role_map, &raw_role);
        let Some(k) = d.get("K") else { return };
        let items: Vec<Object> = match k {
            Object::Array(a) => a.clone(),
            Object::Ref(_) if doc.resolve(k).as_array().is_some() => {
                doc.resolve(k).as_array().cloned().unwrap_or_default()
            }
            other => vec![other.clone()],
        };
        let mut mcids: Vec<(u32, u32)> = Vec::new(); // (page, mcid)
        for it in &items {
            match it {
                Object::Int(m) if *m >= 0 => {
                    let m = *m as u32;
                    if let Some(page) = parent.get(&(elem, m)).copied().or(own_page) {
                        mcids.push((page, m));
                    }
                }
                Object::Dict(mcr) if mcr.name("Type") == Some(b"MCR") => {
                    if let Some(m) = mcr
                        .get("MCID")
                        .map(|o| doc.resolve(o))
                        .and_then(|o| o.as_i64())
                        .filter(|&v| v >= 0)
                    {
                        let m = m as u32;
                        let page = mcr
                            .get("Pg")
                            .and_then(|o| o.as_ref())
                            .and_then(|r| page_by_obj.get(&r).copied())
                            .or_else(|| parent.get(&(elem, m)).copied())
                            .or(own_page);
                        if let Some(page) = page {
                            mcids.push((page, m));
                        }
                    }
                }
                Object::Ref(r) => {
                    if let Some(rd) = doc.get(*r).and_then(|o| o.as_dict()) {
                        if rd.name("Type") == Some(b"MCR") {
                            if let Some(m) = rd
                                .get("MCID")
                                .map(|o| doc.resolve(o))
                                .and_then(|o| o.as_i64())
                                .filter(|&v| v >= 0)
                            {
                                let m = m as u32;
                                let page = rd
                                    .get("Pg")
                                    .and_then(|o| o.as_ref())
                                    .and_then(|p| page_by_obj.get(&p).copied())
                                    .or_else(|| parent.get(&(elem, m)).copied())
                                    .or(own_page);
                                if let Some(page) = page {
                                    mcids.push((page, m));
                                }
                            }
                        } else if rd.name("S").is_some() {
                            walk(
                                doc,
                                *r,
                                own_page,
                                parent,
                                page_by_obj,
                                texts,
                                role_map,
                                leaves,
                                depth + 1,
                            );
                        }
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
            Object::Ref(_) if doc.resolve(k).as_array().is_some() => {
                doc.resolve(k).as_array().cloned().unwrap_or_default()
            }
            other => vec![other.clone()],
        };
        for it in &items {
            if let Object::Ref(r) = it {
                let is_elem = doc
                    .get(*r)
                    .and_then(|o| o.as_dict())
                    .is_some_and(|d| d.name("S").is_some());
                if is_elem {
                    walk(
                        &doc,
                        *r,
                        None,
                        &parent,
                        &page_by_obj,
                        &texts,
                        &role_map,
                        &mut leaves,
                        0,
                    );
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

fn fenwick_add(bit: &mut [u64], mut i: usize) {
    while i < bit.len() {
        bit[i] += 1;
        i += i & i.wrapping_neg();
    }
}

fn fenwick_sum(bit: &[u64], mut i: usize) -> u64 {
    let mut s = 0u64;
    while i > 0 {
        s += bit[i];
        i -= i & i.wrapping_neg();
    }
    s
}

fn compare(args: &[String]) -> ExitCode {
    use std::collections::VecDeque;
    if args.len() < 2 {
        usage();
    }
    let a: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&args[0]).unwrap()).unwrap();
    let b: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let la = a["leaves"].as_array().cloned().unwrap_or_default();
    let lb = b["leaves"].as_array().cloned().unwrap_or_default();
    let roles_a: Vec<String> = la
        .iter()
        .map(|v| v["role"].as_str().unwrap_or("").to_string())
        .collect();
    let texts_a: Vec<String> = la
        .iter()
        .map(|v| norm(v["text"].as_str().unwrap_or("")))
        .collect();
    let roles_b: Vec<String> = lb
        .iter()
        .map(|v| v["role"].as_str().unwrap_or("").to_string())
        .collect();
    let texts_b: Vec<String> = lb
        .iter()
        .map(|v| norm(v["text"].as_str().unwrap_or("")))
        .collect();

    // Index lb by exact normalized text and by 20-byte prefix (UTF-8 char boundary safe) so
    // matching runs in O(N) even on 150k-leaf documents.
    fn prefix_key(s: &str) -> Option<&str> {
        if s.len() < 20 {
            return None;
        }
        let mut end = 20;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        Some(&s[..end])
    }
    let mut exact_idx: HashMap<&str, VecDeque<usize>> = HashMap::new();
    let mut prefix_idx: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, t) in texts_b.iter().enumerate() {
        exact_idx.entry(t.as_str()).or_default().push_back(i);
        if let Some(pk) = prefix_key(t) {
            prefix_idx.entry(pk).or_default().push(i);
        }
    }

    // Judge recall of the publisher's asserted structure: every expected leaf should be
    // rebuilt with the same role, in order. Extra rebuilt leaves are not penalised.
    let mut used = vec![false; lb.len()];
    let mut positions: Vec<usize> = Vec::new();
    let mut role_ok = 0usize;
    for (ea_idx, et) in texts_a.iter().enumerate() {
        if et.is_empty() {
            continue;
        }
        // Preserve earliest unused index matching texts_match(tb, et): check exact queue and
        // prefix bucket, taking the smallest unused index that matches.
        let mut best: Option<usize> = None;
        if let Some(q) = exact_idx.get_mut(et.as_str()) {
            while let Some(&i) = q.front() {
                if used[i] {
                    q.pop_front();
                } else {
                    best = Some(i);
                    break;
                }
            }
        }
        if let Some(pk) = prefix_key(et)
            && let Some(bucket) = prefix_idx.get(pk)
        {
            for &i in bucket {
                if let Some(b) = best
                    && i >= b
                {
                    break;
                }
                if !used[i] && texts_match(&texts_b[i], et) {
                    best = Some(i);
                    break;
                }
            }
        }
        if let Some(i) = best {
            used[i] = true;
            positions.push(i);
            if roles_b[i] == roles_a[ea_idx] {
                role_ok += 1;
            }
        }
    }
    let expected = texts_a.iter().filter(|t| !t.is_empty()).count();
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
    // Compute exact Kendall tau (concordant vs discordant pairs) in O(N log N) via Fenwick tree.
    let n_pos = lb.len().max(1);
    let mut bit = vec![0u64; n_pos + 2];
    let mut conc = 0u64;
    let mut disc = 0u64;
    for (seen, &pos) in positions.iter().enumerate() {
        let p1 = pos + 1;
        let less = fenwick_sum(&bit, p1.saturating_sub(1));
        let greater = (seen as u64).saturating_sub(fenwick_sum(&bit, p1));
        conc += less;
        disc += greater;
        fenwick_add(&mut bit, p1);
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
