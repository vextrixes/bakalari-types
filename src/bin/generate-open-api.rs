fn main() {
    #[cfg(feature = "OpenAPI")]
    {
        use bakalari_types::endpoints::ApiDoc;
        use utoipa::{
            OpenApi,
            openapi::{ServerBuilder, ServerVariableBuilder},
        };

        let server = ServerBuilder::new()
            .url("https://{host}")
            .parameter(
                "host",
                ServerVariableBuilder::new().default_value("api.example.com"),
            )
            .build();

        let mut api = ApiDoc::openapi();
        api.servers = Some(vec![server]);
        let json = api.to_pretty_json().unwrap();
        println!("{json}");
    }
    #[cfg(not(feature = "OpenAPI"))]
    {
        eprintln!("OpenAPI feature not enabled")
    }
}