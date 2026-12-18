//! Core scoring for ARA 2055 — Future Mobility Atlas.
pub const AGENTE: &str = "ara2055";
pub const PORTA: u16 = 20550;
pub const VERSAO: &str = "1.0.0";
pub const ACCENT: &str = "#4ade80";
pub const FIELD_A: &str = "speed_kmh";
pub const FIELD_B: &str = "emissions_g_km";
pub const FIELD_C: &str = "cost_per_km";

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

#[derive(Clone, Debug)]
pub struct Scored {
    pub name: String,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub score: f64,
    pub band: &'static str,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub items: Vec<Scored>,
    pub average: f64,
    pub top: String,
}

pub fn demo_items() -> Vec<Item> {
    vec![
        Item { name: "E-bike".into(), a: 25.0, b: 5.0, c: 0.2 },
        Item { name: "Tram".into(), a: 35.0, b: 30.0, c: 0.6 },
        Item { name: "Bus rapid transit".into(), a: 30.0, b: 55.0, c: 0.4 },
        Item { name: "Robotaxi".into(), a: 40.0, b: 120.0, c: 1.8 },
        Item { name: "Walking".into(), a: 5.0, b: 0.0, c: 0.0 },
        Item { name: "Regional train".into(), a: 90.0, b: 40.0, c: 0.5 },
    ]
}

pub fn band(score: f64) -> &'static str {
    if score >= 75.0 {
        "high"
    } else if score >= 55.0 {
        "moderate"
    } else if score >= 35.0 {
        "watch"
    } else {
        "low"
    }
}

fn norm(v: f64, cap: f64, invert: bool) -> f64 {
    let x = (v / cap).clamp(0.0, 1.0);
    if invert { 1.0 - x } else { x }
}

pub fn score_item(it: &Item) -> f64 {
    let total = 0.3 * norm(it.a, 120.0, false)
        + 0.4 * norm(it.b, 250.0, true)
        + 0.3 * norm(it.c, 5.0, true);
    ((total * 100.0 + 1e-9) * 10.0).round() / 10.0
}

pub fn analyze(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() {
        return Err("items must be a non-empty list".into());
    }
    let mut out: Vec<Scored> = Vec::new();
    let mut sum = 0.0;
    for it in items {
        if it.name.trim().is_empty() {
            return Err("each item needs a name".into());
        }
        let s = score_item(it);
        sum += s;
        out.push(Scored { name: it.name.clone(), a: it.a, b: it.b, c: it.c, score: s, band: band(s) });
    }
    out.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap().then(x.name.cmp(&y.name)));
    let average = ((sum / out.len() as f64 + 1e-9) * 10.0).round() / 10.0;
    let top = out[0].name.clone();
    Ok(Summary { items: out, average, top })
}

pub fn demo() -> Summary {
    analyze(&demo_items()).expect("demo items are valid")
}

pub fn report(s: &Summary, lang: &str) -> String {
    let title = match lang {
        "pt" => "ARA 2055 — Atlas de Mobilidade Futura",
        "es" => "ARA 2055 — Atlas de Movilidad Futura",
        _ => "ARA 2055 — Future Mobility Atlas",
    };
    let mut out = format!("{} (demo, 2026-12-18)", title);
    for r in &s.items {
        out.push_str(&format!("\n- {:<22} {:5.1}  {}", r.name, r.score, r.band));
    }
    out.push_str(&format!("\naverage {:.1} · top {} · {} items", s.average, s.top, s.items.len()));
    out
}
