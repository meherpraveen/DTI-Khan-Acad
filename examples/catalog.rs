//! Source material for the short, silent explainer videos.
fn main() {
    println!(
        "{}",
        serde_json::to_string(adult_learning::catalog::PATHS).unwrap()
    );
}
