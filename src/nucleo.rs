//! Core: a small curated catalog of emblematic regional dishes and the
//! ingredient connections between them. Pure functions, no I/O.

#[derive(Debug, Clone)]
pub struct Dish {
    pub name: &'static str,
    pub region: &'static str,
    pub ingredients: &'static [&'static str],
    pub technique: &'static str,
    pub heritage: f64, // 0..10
    pub curiosity_en: &'static str,
    pub curiosity_pt: &'static str,
    pub curiosity_es: &'static str,
}

pub fn catalog() -> Vec<Dish> {
    vec![
        Dish { name: "Pão de queijo", region: "Minas Gerais", ingredients: &["cassava", "cheese", "milk", "egg"],
            technique: "scalded cassava starch", heritage: 8.0,
            curiosity_en: "The stretch comes from scalding cassava starch with hot milk and fat before the cheese goes in.",
            curiosity_pt: "A elasticidade vem de escaldar o polvilho de mandioca com leite quente e gordura antes do queijo.",
            curiosity_es: "La elasticidad viene de escaldar el almidón de yuca con leche caliente y grasa antes del queso." },
        Dish { name: "Acarajé", region: "Bahia", ingredients: &["black-eyed peas", "onion", "palm oil", "shrimp"],
            technique: "fried bean batter", heritage: 9.0,
            curiosity_en: "The batter is beaten by hand to trap air, then fried in dendê palm oil until deeply golden.",
            curiosity_pt: "A massa é batida à mão para incorporar ar e frita no azeite de dendê até dourar bem.",
            curiosity_es: "La masa se bate a mano para incorporar aire y se fríe en aceite de dendê hasta dorarse." },
        Dish { name: "Tacacá", region: "Pará", ingredients: &["cassava", "jambu", "shrimp", "tucupi"],
            technique: "hot broth in a cuia bowl", heritage: 9.0,
            curiosity_en: "Jambu leaves make the mouth tingle; the tucupi broth comes from pressed wild cassava, carefully cooked.",
            curiosity_pt: "As folhas de jambu fazem a boca tremer; o tucupi vem da mandioca-brava prensada e bem cozida.",
            curiosity_es: "Las hojas de jambu hacen temblar la boca; el tucupí viene de la yuca brava prensada y bien cocida." },
        Dish { name: "Churrasco", region: "Rio Grande do Sul", ingredients: &["beef", "coarse salt", "cassava"],
            technique: "slow ember roasting", heritage: 8.0,
            curiosity_en: "Only coarse salt seasons the meat; the ritual is the slow fire and the shared skewer.",
            curiosity_pt: "Só o sal grosso tempera a carne; o ritual é o fogo lento e o espeto compartilhado.",
            curiosity_es: "Solo la sal gruesa sazona la carne; el ritual es el fuego lento y el espeto compartido." },
        Dish { name: "Bolo de rolo", region: "Pernambuco", ingredients: &["guava", "wheat flour", "egg", "butter"],
            technique: "paper-thin rolled layers", heritage: 7.0,
            curiosity_en: "Dozens of paper-thin sponge layers are rolled with guava paste, like a sweet tree trunk in cross-section.",
            curiosity_pt: "Dezenas de camadas finíssimas de massa são enroladas com goiabada, como um tronco doce em corte.",
            curiosity_es: "Decenas de capas finísimas de bizcocho se enrollan con pasta de guayaba, como un tronco dulce en corte." },
        Dish { name: "Arroz com pequi", region: "Goiás", ingredients: &["pequi", "rice", "chicken", "garlic"],
            technique: "one-pot rice", heritage: 7.0,
            curiosity_en: "Pequi perfumes the whole pot; you eat around its spiny core, never biting through it.",
            curiosity_pt: "O pequi perfuma a panela inteira; come-se ao redor do caroço espinhoso, sem morder através dele.",
            curiosity_es: "El pequi perfuma toda la olla; se come alrededor de su hueso espinoso, sin morderlo." },
        Dish { name: "Arroz de cuxá", region: "Maranhão", ingredients: &["rice", "shrimp", "sorrel leaves", "sesame"],
            technique: "green herb rice", heritage: 8.0,
            curiosity_en: "Vinagreira (sorrel) leaves turn the rice green and tangy; toasted sesame finishes the dish.",
            curiosity_pt: "As folhas de vinagreira deixam o arroz verde e ácido; o gergelim torrado finaliza o prato.",
            curiosity_es: "Las hojas de vinagreira vuelven el arroz verde y ácido; el sésamo tostado termina el plato." },
        Dish { name: "Barreado", region: "Paraná", ingredients: &["beef", "cassava", "onion", "bay leaf"],
            technique: "clay pot sealed with cassava paste", heritage: 8.0,
            curiosity_en: "The clay pot is sealed with a cassava-flour paste (the 'barro') and cooks for many hours until the meat shreds.",
            curiosity_pt: "A panela de barro é vedada com uma pasta de farinha de mandioca (o 'barro') e cozinha por horas até a carne desfiar.",
            curiosity_es: "La olla de barro se sella con una pasta de harina de yuca (el 'barro') y cocina por horas hasta deshebrar la carne." },
    ]
}

/// Normalize an ingredient name: lowercase, trim, Portuguese aliases.
pub fn normalize(raw: &str) -> String {
    let s = raw.trim().to_lowercase();
    match s.as_str() {
        "mandioca" | "aipim" | "macaxeira" | "polvilho" | "yuca" => "cassava".into(),
        "camarão" | "camarao" => "shrimp".into(),
        "arroz" => "rice".into(),
        "queijo" => "cheese".into(),
        "leite" => "milk".into(),
        "ovo" | "ovos" => "egg".into(),
        "cebola" => "onion".into(),
        "carne" | "carne bovina" => "beef".into(),
        "goiaba" | "goiabada" => "guava".into(),
        "frango" => "chicken".into(),
        "alho" => "garlic".into(),
        "manteiga" => "butter".into(),
        "gergelim" => "sesame".into(),
        "dendê" | "dende" | "azeite de dendê" => "palm oil".into(),
        other => other.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct Match {
    pub dish: String,
    pub region: String,
    pub technique: String,
    pub matched: Vec<String>,
    pub missing: Vec<String>,
    pub score: f64,
    pub curiosity_en: String,
    pub curiosity_pt: String,
    pub curiosity_es: String,
}

#[derive(Debug, Clone)]
pub struct Connection {
    pub a: String,
    pub b: String,
    pub shared: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Summary {
    pub matches: Vec<Match>,
    pub connections: Vec<Connection>,
    pub unknown: Vec<String>,
    pub count: usize,
    pub top: String,
}

pub fn explore(pantry: &[String]) -> Result<Summary, String> {
    if pantry.is_empty() {
        return Err("ingredients must not be empty".into());
    }
    let have: Vec<String> = pantry.iter().map(|p| normalize(p)).collect();
    let cat = catalog();
    let known: Vec<&str> = cat.iter().flat_map(|d| d.ingredients.iter().copied()).collect();
    let mut unknown: Vec<String> = Vec::new();
    for h in &have {
        if !known.contains(&h.as_str()) && !unknown.contains(h) {
            unknown.push(h.clone());
        }
    }
    let mut matches: Vec<Match> = Vec::new();
    for d in &cat {
        let matched: Vec<String> = d.ingredients.iter()
            .filter(|i| have.iter().any(|h| h == *i))
            .map(|s| s.to_string()).collect();
        if matched.is_empty() { continue; }
        let missing: Vec<String> = d.ingredients.iter()
            .filter(|i| !have.iter().any(|h| h == *i))
            .map(|s| s.to_string()).collect();
        let coverage = matched.len() as f64 / d.ingredients.len() as f64;
        let score = (coverage * 70.0 + d.heritage * 3.0 * 10.0 / 10.0).min(100.0);
        let score = (score * 100.0).round() / 100.0;
        matches.push(Match {
            dish: d.name.into(), region: d.region.into(), technique: d.technique.into(),
            matched, missing, score,
            curiosity_en: d.curiosity_en.into(), curiosity_pt: d.curiosity_pt.into(),
            curiosity_es: d.curiosity_es.into(),
        });
    }
    matches.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap()
        .then_with(|| a.dish.cmp(&b.dish)));
    // Connections: matched dishes sharing any catalog ingredient.
    let mut connections = Vec::new();
    for i in 0..cat.len() {
        for j in (i + 1)..cat.len() {
            let (a, b) = (&cat[i], &cat[j]);
            if !matches.iter().any(|m| m.dish == a.name) { continue; }
            if !matches.iter().any(|m| m.dish == b.name) { continue; }
            let shared: Vec<String> = a.ingredients.iter()
                .filter(|x| b.ingredients.contains(x))
                .map(|s| s.to_string()).collect();
            if !shared.is_empty() {
                connections.push(Connection { a: a.name.into(), b: b.name.into(), shared });
            }
        }
    }
    connections.sort_by(|x, y| y.shared.len().cmp(&x.shared.len())
        .then_with(|| x.a.cmp(&y.a)).then_with(|| x.b.cmp(&y.b)));
    let top = matches.first().map(|m| m.dish.clone()).unwrap_or_default();
    Ok(Summary { count: matches.len(), matches, connections, unknown, top })
}

pub fn demo_pantry() -> Vec<String> {
    vec!["cassava".into(), "shrimp".into(), "rice".into()]
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
        .replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}

fn arr(v: &[String]) -> String {
    format!("[{}]", v.iter().map(|s| format!("\"{}\"", esc(s))).collect::<Vec<_>>().join(","))
}

pub fn summary_json(s: &Summary) -> String {
    let ms: Vec<String> = s.matches.iter().map(|m| format!(
        "{{\"dish\":\"{}\",\"region\":\"{}\",\"technique\":\"{}\",\"matched\":{},\"missing\":{},\"score\":{:.2},\"curiosity\":{{\"en\":\"{}\",\"pt\":\"{}\",\"es\":\"{}\"}}}}",
        esc(&m.dish), esc(&m.region), esc(&m.technique), arr(&m.matched), arr(&m.missing),
        m.score, esc(&m.curiosity_en), esc(&m.curiosity_pt), esc(&m.curiosity_es))).collect();
    let cs: Vec<String> = s.connections.iter().map(|c| format!(
        "{{\"a\":\"{}\",\"b\":\"{}\",\"shared\":{}}}",
        esc(&c.a), esc(&c.b), arr(&c.shared))).collect();
    format!("{{\"count\":{},\"top\":\"{}\",\"matches\":[{}],\"connections\":[{}],\"unknown\":{}}}",
        s.count, esc(&s.top), ms.join(","), cs.join(","), arr(&s.unknown))
}
