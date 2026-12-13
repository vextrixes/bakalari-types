use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_gdpr_objection,
    Post,
    crate::endpoints::Url::from_str("/api/3/gdpr/commissioner/send-objection"),
    true,
    Json,
    (),
    String,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: true,
        request_body_description: Some("TODO"),
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    put_gdpr_consent_revoke,
    Put,
    crate::endpoints::Url {
        path: "/api/3/gdpr/consent/{id}/revoke-request",
        query_params: &[crate::endpoints::Param::String("notice")],
        url_params: &[crate::endpoints::Param::String("id")]
    },
    true,
    Json,
    (),
    (),
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    put_gdpr_consent_agree,
    Put,
    crate::endpoints::Url {
        path: "/api/3/gdpr/consent/{id}/agree",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("id")]
    },
    true,
    Json,
    (),
    (),
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    put_gdpr_consent_disagree,
    Put,
    crate::endpoints::Url {
        path: "/api/3/gdpr/consent/{id}/disagree",
        query_params: &[crate::endpoints::Param::String("notice")],
        url_params: &[crate::endpoints::Param::String("id")]
    },
    true,
    Json,
    (),
    (),
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    get_gdpr_consents_count,
    Get,
    crate::endpoints::Url::from_str("/api/3/gdpr/consents/person/new"),
    true,
    i64,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

//TODO unknown request type
new_endpoint!(
    post_gdpr_report,
    Post,
    crate::endpoints::Url::from_str("/api/3/gdpr/commissioner/send-report"),
    true,
    Json,
    (),
    (),
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: true,
        request_body_description: Some("TODO"),
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    get_gdpr_commissioners,
    Get,
    crate::endpoints::Url::from_str("/api/3/gdpr/commissioners"),
    true,
    crate::gdpr::Commissioners,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    get_gdpr_child_consents,
    Get,
    crate::endpoints::Url::from_str("/api/3/gdpr/consents/person/child"),
    true,
    crate::gdpr::Consents,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);

new_endpoint!(
    get_gdpr_consents,
    Get,
    crate::endpoints::Url::from_str("/api/3/gdpr/consents/person"),
    true,
    crate::gdpr::Consents,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("GDPR")]
    }
);
