//! Names declared by the number-form generator, for readers of the plain API.

pub(crate) fn names() -> std::collections::BTreeSet<String> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|line| line.split(['(', '<']).next())
                .filter(|name| name.ends_with("_f32") || name.ends_with("_ratio"))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}
