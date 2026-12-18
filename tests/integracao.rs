use ara2055::grafico::chart_svg;
use ara2055::json::{parse_items, summary_json};
use ara2055::nucleo::{analyze, band, demo, demo_items, report, score_item};
use ara2055::web::PAGINA;

#[test]
fn demo_deterministic_and_ranked() {
    assert_eq!(demo().items.len(), 6);
    assert_eq!(demo().top, demo().items[0].name);
    assert_eq!(report(&demo(), "en"), report(&demo(), "en"));
    let scores: Vec<f64> = demo().items.iter().map(|r| r.score).collect();
    let mut sorted = scores.clone();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    assert_eq!(scores, sorted);
}

#[test]
fn bands_and_bounds() {
    assert_eq!(band(90.0), "high");
    assert_eq!(band(60.0), "moderate");
    assert_eq!(band(40.0), "watch");
    assert_eq!(band(10.0), "low");
    for it in demo_items() {
        let s = score_item(&it);
        assert!((0.0..=100.0).contains(&s));
    }
}

#[test]
fn empty_rejected() {
    assert!(analyze(&[]).is_err());
}

#[test]
fn report_three_languages() {
    for lang in ["en", "pt", "es"] {
        assert!(report(&demo(), lang).contains("2026-12-18"));
    }
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("#4ade80"));
}

#[test]
fn example_file_and_json() {
    let data = std::fs::read_to_string("exemplo/items.json").unwrap();
    let items = parse_items(&data).unwrap();
    assert_eq!(items.len(), 6);
    let json = summary_json(&demo());
    assert!(json.contains("\"count\":6"));
}

#[test]
fn trilingual_dictionaries_same_keys() {
    for key in ["subtitle", "scoreLabel", "average", "topItem", "itemsLabel", "analyze", "inputLabel", "results", "bandHigh", "bandModerate", "bandWatch", "bandLow", "privacy", "limits", "demoNote", "fieldA", "fieldB", "fieldC", "errorMsg", "localOnly"] {
        let needle = format!("\"{}\":", key);
        assert_eq!(PAGINA.matches(&needle).count(), 3, "key {}", key);
    }
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara2055-lang"] {
        assert!(PAGINA.contains(needle), "missing {}", needle);
    }
}

#[test]
fn readmes_exist_and_link() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        assert!(text.contains("README.pt-BR.md"), "{}", name);
        assert!(text.contains("README.es.md"), "{}", name);
        assert!(text.contains("assets/demo.gif"), "{}", name);
    }
}
