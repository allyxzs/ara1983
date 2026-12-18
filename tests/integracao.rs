use ara1983::grafico::grafico_svg;
use ara1983::nucleo::{demo_input, parse_input, plan_texture, TextureInput};
use ara1983::web::PAGE;

fn input(crisp: f64, creamy: f64, chewy: f64, juicy: f64, tender: f64, contrast: bool) -> TextureInput {
    TextureInput { crisp, creamy, chewy, juicy, tender, warm_cold_contrast: contrast }
}

#[test]
fn demo_stack() {
    let r = plan_texture(&demo_input()).unwrap();
    assert_eq!(r.contrast_score, 60.0);
    assert_eq!(r.balance, "lively");
    assert_eq!(r.total, 29.0);
    assert_eq!(r.dominant, "crisp");
    assert!(r.missing.is_empty());
    assert_eq!(r.layer_order, vec!["crisp", "juicy", "creamy", "tender", "chewy"]);
    assert!(r.suggestions.is_empty());
    assert!(r.warnings.is_empty());
}

#[test]
fn flat_and_warnings() {
    let flat = plan_texture(&input(5.0, 5.0, 5.0, 5.0, 5.0, false)).unwrap();
    assert_eq!(flat.balance, "flat");
    assert!(flat.warnings.iter().any(|w| w == "monotonous"));
    assert!(flat.suggestions.iter().any(|s| s == "warm_cold"));
    let soggy = plan_texture(&input(8.0, 1.0, 9.0, 9.0, 2.0, true)).unwrap();
    assert!(soggy.warnings.iter().any(|w| w == "soggy_risk"));
    assert!(soggy.warnings.iter().any(|w| w == "heavy_chew"));
    assert_eq!(soggy.missing, vec!["creamy"]);
    assert!(soggy.suggestions.iter().any(|s| s == "add_cream_base"));
}

#[test]
fn validation_and_parse() {
    assert!(plan_texture(&input(11.0, 1.0, 1.0, 1.0, 1.0, false)).is_err());
    assert!(plan_texture(&input(0.0, 0.0, 0.0, 0.0, 0.0, false)).is_err());
    let parsed = parse_input(
        "{\"crisp\": 8, \"creamy\": 6, \"chewy\": 3, \"juicy\": 7, \"tender\": 5, \"warm_cold_contrast\": true}",
    )
    .unwrap();
    assert_eq!(plan_texture(&parsed).unwrap().contrast_score, 60.0);
    assert!(parse_input("{}").is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

fn i18n_segment(lang: &str) -> String {
    let marker = format!("\"{}\": {{", lang);
    let start = PAGE.find(&marker).unwrap_or_else(|| panic!("missing {} dict", lang)) + marker.len();
    let rest = &PAGE[start..];
    let end = [rest.find("}, \""), rest.find("}};\nvar FIELDS")]
        .into_iter().flatten().min().unwrap_or(rest.len());
    rest[..end].to_string()
}

fn keys_of(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let chars: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < chars.len() && chars[j] != '"' {
                if chars[j] == '\\' {
                    j += 1;
                }
                if j < chars.len() {
                    s.push(chars[j]);
                    j += 1;
                }
            }
            // a key is a quoted string followed by ':'
            let mut k = j + 1;
            while k < chars.len() && chars[k] == ' ' {
                k += 1;
            }
            if k < chars.len() && chars[k] == ':' {
                keys.push(s);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys.sort();
    keys
}

#[test]
fn page_trilingual_equal_keys() {
    let en = keys_of(&i18n_segment("en"));
    assert!(!en.is_empty());
    assert_eq!(keys_of(&i18n_segment("pt")), en);
    assert_eq!(keys_of(&i18n_segment("es")), en);
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("data-lang=\"pt\""));
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png"] {
            assert!(text.contains(link), "{} missing {}", f, link);
        }
    }
}
