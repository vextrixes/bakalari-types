use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_substitutions,
    Get,
    crate::endpoints::Url::from_str("/api/3/substitutions"),
    true,
    crate::substitutions::Substitutions,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Substitutions")]
    }
);

new_endpoint!(
    get_substitution_cycles,
    Get,
    crate::endpoints::Url::from_str("/api/3/substitutions/cycles"),
    true,
    crate::substitutions::SubstitutionCycles,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Substitutions")]
    }
);
