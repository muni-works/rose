//! Just enough of the loon source to list its parts: `let`, `fn`, `str`, `map`, vectors.
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum X { Sym(String), Str(String), List(Vec<X>), Vec(Vec<X>), Fun(Vec<String>, Vec<X>, Env) }
type Env = BTreeMap<String, X>;

#[derive(Clone)]
pub struct Part { pub refdes: String, pub value: String, pub foot: String, pub symbol: String, pub pins: BTreeMap<String, String> }

fn tokens(s: &str) -> Vec<String> {
    let (mut out, mut it) = (vec![], s.chars().peekable());
    while let Some(c) = it.next() {
        match c {
            ';' => while it.peek().is_some_and(|c| *c != '\n') { it.next(); },
            '"' => { let mut t = String::from("\""); while let Some(c) = it.next() { if c == '"' { break } if c == '\\' { t.extend(it.next()); } else { t.push(c) } } out.push(t) }
            '#' if it.peek() == Some(&'[') => { it.next(); out.push("#[".into()) }
            '[' | ']' => out.push(c.into()),
            c if c.is_whitespace() => {}
            c => { let mut t = String::from(c); while it.peek().is_some_and(|c| !c.is_whitespace() && !"[];\"".contains(*c)) { t.extend(it.next()); } out.push(t) }
        }
    }
    out
}

fn read(t: &[String], k: &mut usize) -> X {
    let x = &t[*k]; *k += 1;
    if x == "[" || x == "#[" {
        let mut v = vec![];
        while t[*k] != "]" { v.push(read(t, k)); }
        *k += 1;
        return if x == "[" { X::List(v) } else { X::Vec(v) };
    }
    x.strip_prefix('"').map_or_else(|| X::Sym(x.clone()), |s| X::Str(s.into()))
}

fn text(x: &X) -> String { match x { X::Sym(s) | X::Str(s) => s.clone(), _ => String::new() } }

/// Functions that never carry a part.
const KNOWN: [&str; 2] = ["chunk", "concat"];

struct Run { parts: Vec<Part>, odd: Vec<String>, more: Vec<(String, String, String)> }

impl Run {
    fn call(&mut self, f: X, args: Vec<X>) -> X {
        let X::Fun(names, body, mut env) = f else { return X::Vec(args) };
        env.extend(names.into_iter().zip(args));
        let mut last = X::Vec(vec![]);
        for b in &body { last = self.eval(b, &mut env); }
        last
    }
    fn eval(&mut self, x: &X, env: &mut Env) -> X {
        match x {
            X::Sym(s) => env.get(s).cloned().unwrap_or_else(|| x.clone()),
            X::Vec(v) => X::Vec(v.iter().map(|x| self.eval(x, env)).collect()),
            X::List(v) if !v.is_empty() => {
                let head = text(&v[0]);
                match head.as_str() {
                    "let" => { let y = self.eval(&v[2], env); env.insert(text(&v[1]), y); X::Vec(vec![]) }
                    "fn" => { let X::List(p) = &v[1] else { panic!("fn") }; X::Fun(p.iter().map(text).collect(), v[2..].to_vec(), env.clone()) }
                    "str" => X::Str(v[1..].iter().map(|x| text(&self.eval(x, env))).collect()),
                    "+" | "-" | "*" => {
                        let n: Vec<f64> = v[1..].iter().map(|x| text(&self.eval(x, env)).parse().unwrap_or(f64::NAN)).collect();
                        X::Sym(match head.as_str() { "+" => n.iter().sum::<f64>(), "*" => n.iter().product(), _ => n[0] - n[1..].iter().sum::<f64>() }.to_string())
                    }
                    // A pin added to a net outside `part`: [EcadConn "GND" "U29.9"].
                    "EcadConn" if v.len() == 3 => { let a = [text(&self.eval(&v[1], env)), text(&self.eval(&v[2], env))]; if let Some((r, n)) = a[1].split_once('.') { self.more.push((r.into(), n.into(), a[0].clone())); } X::Vec(vec![]) }
                    "nth" => { let (l, k) = (self.eval(&v[1], env), text(&self.eval(&v[2], env)).parse::<usize>().unwrap_or(usize::MAX)); match l { X::Vec(l) => l.get(k).cloned().unwrap_or(X::Vec(vec![])), _ => X::Vec(vec![]) } }
                    "map" => { let f = self.eval(&v[1], env); let X::Vec(l) = self.eval(&v[2], env) else { return X::Vec(vec![]) }; X::Vec(l.into_iter().map(|a| self.call(f.clone(), vec![a])).collect()) }
                    // The real `part` draws a symbol; here it is the leaf that gets recorded.
                    "part" => {
                        let a: Vec<X> = v[1..].iter().map(|x| self.eval(x, env)).collect();
                        let X::Vec(p) = &a[4] else { return X::Vec(vec![]) };
                        let pins = p.chunks(2).map(|c| (text(&c[0]), text(&c[1]))).collect();
                        self.parts.push(Part { refdes: text(&a[0]), value: text(&a[2]), foot: text(&a[3]), symbol: text(&a[1]), pins });
                        X::Vec(vec![])
                    }
                    _ => { let args: Vec<X> = v[1..].iter().map(|x| self.eval(x, env)).collect(); match env.get(&head).cloned() { Some(f @ X::Fun(..)) => self.call(f, args), _ => {
                        // Drawing forms start with a capital; anything else in lower case is a function this reader does not know.
                        if matches!(v[0], X::Sym(_)) && !env.contains_key(&head) && !KNOWN.contains(&head.as_str()) && head.starts_with(|c: char| c.is_lowercase() || "<>=*/".contains(c)) { self.odd.push(format!("unknown function [{head} ...]")); }
                        X::Vec(args)
                    } } }
                }
            }
            _ => x.clone(),
        }
    }
}

/// Net on a pin given by number; an unconnected pin gets a net of its own.
pub fn pin(parts: &[Part], refdes: &str, n: &str) -> String {
    parts.iter().find(|p| p.refdes == refdes).and_then(|p| p.pins.get(n).cloned()).unwrap_or_else(|| format!("#open {refdes}.{n}"))
}

/// The parts, and everything that says this reader did not understand the file.
pub fn read_all(src: &str) -> (Vec<Part>, Vec<String>) {
    let t = tokens(src);
    let (mut k, mut run, mut env) = (0, Run { parts: vec![], odd: vec![], more: vec![] }, Env::new());
    while k < t.len() { let x = read(&t, &mut k); run.eval(&x, &mut env); }
    let mut odd = run.odd;
    for (r, n, net) in run.more { match run.parts.iter_mut().find(|p| p.refdes == r) { Some(p) => { if p.pins.insert(n.clone(), net.clone()).is_some_and(|x| x != net) { odd.push(format!("{r}.{n} is on two nets")) } } None => odd.push(format!("a net names {r}.{n}, but there is no {r}")) } }
    odd.sort(); odd.dedup();
    let mut seen = std::collections::BTreeSet::new();
    for p in &run.parts {
        let good = p.refdes.starts_with(|c: char| c.is_ascii_alphabetic()) && p.refdes.contains(|c: char| c.is_ascii_digit() || c == '_');
        if !good { odd.push(format!("part with the name \"{}\" ({})", p.refdes, p.value)) } else if !seen.insert(p.refdes.clone()) { odd.push(format!("two parts named {}", p.refdes)) }
        if p.pins.iter().any(|(n, x)| n.is_empty() || x.is_empty()) { odd.push(format!("{}: a pin without a number or a net", p.refdes)) }
    }
    if run.parts.is_empty() { odd.push("no parts at all".into()) }
    (run.parts, odd)
}

/// "4.7k", "100n 25V", "1mOhm 3W 1%" to a number.
pub fn number(v: &str) -> Option<f64> {
    // The first word that is a number: some values start with a part number.
    v.split_whitespace().find_map(word)
}
fn word(s: &str) -> Option<f64> {
    let end = s.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(s.len());
    let x: f64 = s[..end].parse().ok()?;
    Some(x * match s[end..].chars().next() { Some('k') => 1e3, Some('M') => 1e6, Some('m') => 1e-3, Some('u') => 1e-6, Some('n') => 1e-9, Some('p') => 1e-12, _ => 1.0 })
}
