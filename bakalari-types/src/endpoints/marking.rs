use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_classification_header,
    Post,
    crate::endpoints::Url {
        path: "/api/3/marking/atoms/{atomId}/headers",
        query_params: &[
            crate::endpoints::Param::String("headerId"),
            crate::endpoints::Param::String("semesterId"),
            crate::endpoints::Param::Bool("usePublishDate")
        ],
        url_params: &[crate::endpoints::Param::String("atomId")]
    },
    true,
    Json,
    crate::marking::HeaderDefinitions,
    crate::marking::HeaderDefinitions,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marking")]
    }
);

new_endpoint!(
    get_header_options,
    Get,
    crate::endpoints::Url {
        path: "/api/3/marking/atom/{atomId}/headerOptions",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("atomId")]
    },
    true,
    crate::marking::HeaderOptions,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marking")]
    }
);

new_endpoint!(
    get_marking_header_definitions,
    Get,
    crate::endpoints::Url {
        path: "/api/3/marking/atoms/{atomId}/headers",
        query_params: &[
            crate::endpoints::Param::String("headerId"),
            crate::endpoints::Param::String("semesterId")
        ],
        url_params: &[crate::endpoints::Param::String("atomId")]
    },
    true,
    crate::marking::HeaderDefinitions,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marking")]
    }
);

new_endpoint!(
    get_atom_marks,
    Get,
    crate::endpoints::Url {
        path: "/api/3/marking/marks/{atomId}",
        query_params: &[crate::endpoints::Param::String("semesterId")],
        url_params: &[crate::endpoints::Param::String("atomId")]
    },
    true,
    crate::marking::AtomMarks,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marking")]
    }
);

new_endpoint!(
    post_mark,
    Post,
    crate::endpoints::Url {
        path: "/api/3/marking/marks/{atomId}",
        query_params: &[
            crate::endpoints::Param::Bool("usePublishDate"),
            crate::endpoints::Param::String("semesterId")
        ],
        url_params: &[crate::endpoints::Param::String("atomId")]
    },
    true,
    Json,
    crate::marking::AtomMarks,
    crate::marking::SaveMarkRequest,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marking")]
    }
);

new_endpoint!(
    get_mark_atoms,
    Get,
    crate::endpoints::Url::from_str("/api/3/marking/atoms"),
    true,
    Vec<crate::marking::Atom>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marking")]
    }
);
