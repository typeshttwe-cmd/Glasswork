//! Lists app ids that appear more than once in the app list (read-only).
fn main() {
    glasswork_win::com_init_sta();
    let list = glasswork_win::apps::list().expect("app list");
    let mut seen = std::collections::HashMap::<String, Vec<String>>::new();
    for a in &list {
        seen.entry(a.id.clone()).or_default().push(a.name.clone());
    }
    println!("{} apps", list.len());
    for (id, names) in seen.iter().filter(|(_, v)| v.len() > 1) {
        println!("DUP {id}: {names:?}");
    }
}
