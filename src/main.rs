use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::ops::BitXor;
use std::path::{Path, PathBuf};

struct GlobalObfuscator {
    symbol_map: HashMap<String, String>,
    reserved: HashSet<String>,
    c_a: u64, c_b: u64, c_c: u64, c_d: u64, c_e: u64,
}

impl GlobalObfuscator {
    fn new(seed: u64) -> Self {
        let mut reserved = HashSet::new();
        let keywords = vec![
            "fn", "let", "mut", "ref", "struct", "enum", "trait", "type", "const", "static",
            "pub", "crate", "use", "mod", "self", "Self", "main", "match", "if",
            "else", "loop", "while", "for", "in", "break", "continue", "return",
            "impl", "where", "async", "await", "move", "dyn", "str", "String",
            "Vec", "u8", "u32", "u64", "i32", "i64", "f32", "f64", "bool", "Option", "Result",
            "true", "false", "Some", "None", "Ok", "Err", "Box", "rc", "Arc", "derive", "unsafe"
        ];
        for k in keywords { reserved.insert(k.to_string()); }

        Self {
            symbol_map: HashMap::new(),
            reserved,
            c_a: seed.wrapping_add(7),
            c_b: seed.wrapping_mul(11),
            c_c: seed.bitxor(0xABCDEF),
            c_d: seed.rotate_left(3),
            c_e: seed.reverse_bits(),
        }
    }

    fn generate_name(&mut self) -> String {
        self.c_a = self.c_a.wrapping_add(1);
        self.c_b = self.c_b.wrapping_add(self.c_a);
        self.c_c = self.c_c.bitxor(self.c_b).wrapping_add(3);
        self.c_d = self.c_d.wrapping_add(self.c_c).rotate_right(2);
        self.c_e = self.c_e.bitxor(self.c_d).wrapping_mul(7);

        format!("_{:x}v{:x}w{:x}x{:x}y{:x}z",
                self.c_a % 0xFFFF, self.c_b % 0xFFFF, self.c_c % 0xFFFF, self.c_d % 0xFFFF, self.c_e % 0xFFFF)
    }

    fn add_to_map(&mut self, name: &str) {
        if !self.reserved.contains(name) && !self.symbol_map.contains_key(name) && name.len() > 1 {
            let new_name = self.generate_name();
            self.symbol_map.insert(name.to_string(), new_name);
        }
    }

    fn scan_for_definitions(&mut self, content: &str) {
        let def_re = Regex::new(r"\b(fn|let|struct|enum|trait|type|const|static)\s+([a-zA-Z_][a-zA-Z0-9_]*)").unwrap();
        for cap in def_re.captures_iter(content) {
            if let Some(m) = cap.get(2) { self.add_to_map(m.as_str()); }
        }
        let field_re = Regex::new(r"\b([a-z_][a-zA-Z0-9_]*)\s*:").unwrap();
        for cap in field_re.captures_iter(content) {
            if let Some(m) = cap.get(1) { self.add_to_map(m.as_str()); }
        }
    }

    fn replace_symbols(&self, content: &str) -> String {
        // Updated regex to ensure group 3 is very clearly defined
        let word_re = Regex::new(r#"(?s)("(\\.|[^"\\])*")|(\b[a-zA-Z_][a-zA-Z0-9_]*\b)"#).unwrap();

        word_re.replace_all(content, |caps: &regex::Captures| {
            if let Some(str_match) = caps.get(1) {
                return str_match.as_str().to_string();
            }

            if let Some(word_match) = caps.get(3) {
                let word = word_match.as_str();
                if let Some(hidden) = self.symbol_map.get(word) {
                    return hidden.clone();
                }
                return word.to_string();
            }
            caps[0].to_string()
        }).to_string()
    }
}

fn process_dir(src: &Path, dst: &Path, obf: &mut GlobalObfuscator, pass: u8) -> io::Result<()> {
    if pass == 2 && !dst.exists() { fs::create_dir_all(dst)?; }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let dest_path = dst.join(entry.file_name());

        if path.is_dir() {
            process_dir(&path, &dest_path, obf, pass)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let content = fs::read_to_string(&path)?;
            if pass == 1 {
                obf.scan_for_definitions(&content);
            } else {
                let out = obf.replace_symbols(&content);
                fs::write(&dest_path, out)?;
            }
        } else if pass == 2 {
            let _ = fs::copy(&path, &dest_path);
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        println!("Usage: <src> <dst> <seed>");
        return;
    }

    let src = PathBuf::from(&args[1]);
    let dst = PathBuf::from(&args[2]);
    let seed: u64 = args[3].parse().unwrap_or(0);
    let mut obf = GlobalObfuscator::new(seed);

    let _ = process_dir(&src, &dst, &mut obf, 1);
    let _ = process_dir(&src, &dst, &mut obf, 2);

    println!("Success! Processed {} symbols.", obf.symbol_map.len());
}