//! Texture and Mouthfeel Lab core: contrast score, balance, layer stack.
//! Design heuristic, not sensory-science measurement.
use crate::json::{escape, fmt_num, get_bool, get_number};

#[derive(Debug, Clone)]
pub struct TextureInput {
    pub crisp: f64,
    pub creamy: f64,
    pub chewy: f64,
    pub juicy: f64,
    pub tender: f64,
    pub warm_cold_contrast: bool,
}

#[derive(Debug, Clone)]
pub struct TextureResult {
    pub contrast_score: f64,
    pub balance: String,
    pub total: f64,
    pub dominant: String,
    pub missing: Vec<String>,
    pub layer_order: Vec<String>,
    pub suggestions: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> TextureInput {
    TextureInput { crisp: 8.0, creamy: 6.0, chewy: 3.0, juicy: 7.0, tender: 5.0, warm_cold_contrast: true }
}

pub fn parse_input(src: &str) -> Result<TextureInput, String> {
    let num = |key: &str| get_number(src, key).ok_or_else(|| format!("missing number field {key}"));
    Ok(TextureInput {
        crisp: num("crisp")?,
        creamy: num("creamy")?,
        chewy: num("chewy")?,
        juicy: num("juicy")?,
        tender: num("tender")?,
        warm_cold_contrast: get_bool(src, "warm_cold_contrast").unwrap_or(false),
    })
}

pub fn plan_texture(input: &TextureInput) -> Result<TextureResult, String> {
    let parts: [(&str, f64); 5] = [
        ("crisp", input.crisp), ("creamy", input.creamy), ("chewy", input.chewy),
        ("juicy", input.juicy), ("tender", input.tender),
    ];
    for (name, v) in parts {
        if !(0.0..=10.0).contains(&v) {
            return Err(format!("{name} must be between 0 and 10"));
        }
    }
    let total: f64 = parts.iter().map(|p| p.1).sum();
    if total <= 0.0 {
        return Err("at least one texture must be above zero".into());
    }
    let mean = total / 5.0;
    let variance: f64 = parts.iter().map(|p| (p.1 - mean).powi(2)).sum::<f64>() / 5.0;
    let sd = variance.sqrt();
    let max = parts.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    let min = parts.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    let mut score = (max - min) * 7.0 + sd * 9.0;
    if input.warm_cold_contrast {
        score += 10.0;
    }
    let contrast_score = score.min(100.0).round();
    let balance = if contrast_score < 35.0 {
        "flat"
    } else if contrast_score < 55.0 {
        "gentle"
    } else if contrast_score < 75.0 {
        "lively"
    } else {
        "dramatic"
    }
    .to_string();
    let dominant = parts.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap().0.to_string();
    let missing: Vec<String> = parts.iter().filter(|p| p.1 < 2.0).map(|p| p.0.to_string()).collect();
    let mut sorted = parts;
    sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let layer_order: Vec<String> = sorted.iter().map(|p| p.0.to_string()).collect();
    let mut suggestions = Vec::new();
    if input.crisp < 3.0 {
        suggestions.push("add_crisp_top".to_string());
    }
    if input.creamy < 3.0 {
        suggestions.push("add_cream_base".to_string());
    }
    if input.juicy < 3.0 {
        suggestions.push("add_juice".to_string());
    }
    if !input.warm_cold_contrast {
        suggestions.push("warm_cold".to_string());
    }
    let mut warnings = Vec::new();
    if input.juicy >= 8.0 && input.crisp >= 6.0 {
        warnings.push("soggy_risk".to_string());
    }
    if max - min <= 2.0 {
        warnings.push("monotonous".to_string());
    }
    if input.chewy >= 9.0 {
        warnings.push("heavy_chew".to_string());
    }
    Ok(TextureResult {
        contrast_score, balance, total, dominant, missing, layer_order, suggestions, warnings,
    })
}

fn list_json(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| format!("\"{}\"", escape(s))).collect();
    format!("[{}]", inner.join(", "))
}

pub fn result_json(r: &TextureResult) -> String {
    format!(
        "{{\"contrast_score\": {}, \"balance\": \"{}\", \"total\": {}, \"dominant\": \"{}\", \"missing\": {}, \"layer_order\": {}, \"suggestions\": {}, \"warnings\": {}}}",
        fmt_num(r.contrast_score), escape(&r.balance), fmt_num(r.total), escape(&r.dominant),
        list_json(&r.missing), list_json(&r.layer_order), list_json(&r.suggestions), list_json(&r.warnings)
    )
}

pub fn result_json_pretty(r: &TextureResult) -> String {
    let pretty_list = |items: &[String]| -> String {
        if items.is_empty() {
            return "[]".to_string();
        }
        let inner: Vec<String> = items.iter().map(|s| format!("    \"{}\"", escape(s))).collect();
        format!("[\n{}\n  ]", inner.join(",\n"))
    };
    format!(
        "{{\n  \"contrast_score\": {},\n  \"balance\": \"{}\",\n  \"total\": {},\n  \"dominant\": \"{}\",\n  \"missing\": {},\n  \"layer_order\": {},\n  \"suggestions\": {},\n  \"warnings\": {}\n}}",
        fmt_num(r.contrast_score), escape(&r.balance), fmt_num(r.total), escape(&r.dominant),
        pretty_list(&r.missing), pretty_list(&r.layer_order),
        pretty_list(&r.suggestions), pretty_list(&r.warnings)
    )
}
