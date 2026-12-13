//! Writes the default settings as JSON (used by the browser design preview).
fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "defaults.json".into());
    let json = serde_json::to_string_pretty(&glasswork_core::Settings::default()).unwrap();
    std::fs::write(&out, json).unwrap();
    println!("wrote {out}");
}
