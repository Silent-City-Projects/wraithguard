pub struct GitIgnore {
    pub content: Vec<String>,
}
impl Default for GitIgnore {
    fn default() -> Self {
        let contents = vec!["build"]
            .iter()
            .map(|s| s.to_owned().to_owned())
            .collect();
        GitIgnore { content: contents }
    }
}
