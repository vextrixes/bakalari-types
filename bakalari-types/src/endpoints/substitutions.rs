use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_substitutions,
    Get,
    crate::endpoints::Url {
        path: "/api/3/substitutions",
        query_params: &[
            crate::endpoints::Param::String("from"),
            crate::endpoints::Param::String("to")
        ],
        url_params: &[]
    },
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
    crate::endpoints::Url {
        path: "/api/3/substitutions/cycles",
        query_params: &[
            crate::endpoints::Param::String("from"),
            crate::endpoints::Param::String("to")
        ],
        url_params: &[]
    },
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
