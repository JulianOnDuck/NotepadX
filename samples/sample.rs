// Sample document used to check syntax highlighting and tab rendering.
use std::collections::HashMap;

const MAX_ITEMS: usize = 1024;

#[derive(Debug, Clone)]
pub struct Record {
    pub name: String,
    pub score: f64,
}

fn average(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let total: f64 = values.iter().sum();
    total / values.len() as f64
}

fn main() {
    /* Block comment spanning
       two lines. */
    let mut map: HashMap<&str, Record> = HashMap::new();
    map.insert("alpha", Record { name: "Alpha".to_string(), score: 91.5 });
    map.insert("beta", Record { name: "Beta".to_string(), score: 78.25 });

    let mut scores = Vec::new();
    for (key, rec) in &map {
        println!("{key}: {rec:?}");
        scores.push(rec.score);
    }
    let avg = average(&scores);
    println!("Average score: {avg:.2} (max items: {MAX_ITEMS})");
}
