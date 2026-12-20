fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&axolotl_image::contracts::openapi_document())
            .expect("OpenAPI")
    );
}
