use ara1363::grafico::chart_svg;
use ara1363::json::parse_ingredients;
use ara1363::nucleo::{catalog, explore, demo_pantry, normalize, summary_json};
use ara1363::web::PAGE;

#[test]
fn demo_finds_tacaca_first() {
    let s = explore(&demo_pantry()).unwrap();
    assert_eq!(s.top, "Tacacá");
    assert_eq!(s.count, 7);
    assert!((s.matches[0].score - 62.0).abs() < 0.01);
}

#[test]
fn portuguese_aliases_normalize() {
    assert_eq!(normalize("Mandioca"), "cassava");
    assert_eq!(normalize("camarão"), "shrimp");
    assert_eq!(normalize("arroz"), "rice");
    let s = explore(&vec!["mandioca".into(), "camarão".into(), "arroz".into()]).unwrap();
    assert_eq!(s.top, "Tacacá");
}

#[test]
fn connections_share_ingredients() {
    let s = explore(&demo_pantry()).unwrap();
    assert!(s.connections.iter().any(|c| c.shared.contains(&"cassava".to_string())));
    assert!(s.connections.iter().any(|c| c.shared.contains(&"shrimp".to_string())));
    assert!(s.connections.len() >= 5);
}

#[test]
fn unknown_ingredients_are_reported_not_guessed() {
    let s = explore(&vec!["cassava".into(), "quinoa".into()]).unwrap();
    assert_eq!(s.unknown, vec!["quinoa".to_string()]);
    assert!(s.count > 0);
}

#[test]
fn empty_pantry_is_an_error() {
    assert!(explore(&[]).is_err());
    assert!(parse_ingredients("{\"ingredients\":[]}").is_err());
    assert!(parse_ingredients("{}").is_err());
}

#[test]
fn catalog_curiosities_are_trilingual() {
    for d in catalog() {
        assert!(!d.curiosity_en.is_empty() && !d.curiosity_pt.is_empty() && !d.curiosity_es.is_empty());
        assert!(d.heritage >= 0.0 && d.heritage <= 10.0);
    }
    assert_eq!(catalog().len(), 8);
}

#[test]
fn json_summary_shape() {
    let j = summary_json(&explore(&demo_pantry()).unwrap());
    assert!(j.contains("\"top\":\"Tacacá\""));
    assert!(j.contains("\"curiosity\""));
    assert!(j.contains("\"connections\""));
}

#[test]
fn chart_is_deterministic_svg() {
    let a = chart_svg();
    assert_eq!(a, chart_svg());
    assert!(a.starts_with("<svg"));
    assert!(a.contains("Tacacá"));
}

#[test]
fn page_is_trilingual_with_saved_preference() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{}\"", lang)));
        assert!(PAGE.contains(&format!("\"{}\":{{", lang)));
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara1363-lang\") || \"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara1363-lang\""));
    assert!(PAGE.contains("<html lang=\"en\">"));
    // every i18n key exists in all three dictionaries
    let keys = &["local", "title", "subtitle", "map", "matches", "connections", "tryit", "tryhint", "run", "score", "shared", "unknown", "stat_matches", "stat_links", "stat_top", "limits", "ok", "err"];
    for k in keys {
        assert_eq!(PAGE.matches(&format!("\"{}\":", k)).count(), 3, "key {}", k);
    }
    assert!(!PAGE.contains("https://cdn"), "no CDN");
}

#[test]
fn readmes_exist_and_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        let head = &text[..text.len().min(1200)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(head.contains(other), "{} links {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:13630"));
    }
}
