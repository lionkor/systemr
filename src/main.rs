mod graph;
mod service;

#[tokio::main]
async fn main() {
    use graph::Graph;
    use service::ServiceFile;
    use std::fs;

    let mut service_files = Vec::new();
    for entry in fs::read_dir("examples").expect("Failed to read examples directory") {
        let entry = entry.expect("Failed to read directory entry");
        let path = entry.path();
        if path.is_file() {
            let contents = fs::read_to_string(&path).expect("Failed to read example.yaml");
            let service_file: ServiceFile =
                serde_yml::from_str(&contents).expect("Failed to parse example.yaml");
            let name_without_extension = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("UnnamedService")
                .to_string();
            service_files.push((service_file, name_without_extension));
        }
    }

    // Construct a Graph from the parsed ServiceFiles
    let mut graph = Graph::new(
        service_files
            .into_iter()
            .map(|sf| sf.0.into_inner(&sf.1))
            .collect(),
    );

    graph.run().await.expect("Graph execution failed");
}
