use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_certificate_terms,
    Get,
    crate::endpoints::Url::from_str("/api/3/marks/final"),
    true,
    crate::semesters::CertificateTerms,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the end of the year marks",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Semester")]
    }
);

new_endpoint!(
    get_pedagogical_measures,
    Get,
    crate::endpoints::Url {
        path: "/api/3/marks/measures",
        query_params: &[crate::endpoints::Param::String("from")],
        url_params: &[]
    },
    true,
    crate::semesters::PedagogicalMeasures,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Semester")]
    }
);
