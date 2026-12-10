use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_classification_header,
    Post,
    "/api/3/marking/atoms/{atomId}/headers",
    true,
    Json,
    crate::marking::HeaderDefinitions,
    crate::marking::HeaderDefinitions,
    true
);

new_endpoint!(
    get_header_options,
    Get,
    "/api/3/marking/atom/{atomId}/headerOptions",
    true,
    crate::marking::HeaderOptions,
    true
);

new_endpoint!(
    get_marking_header_definitions,
    Get,
    "/api/3/marking/atoms/{atomId}/headers",
    true,
    crate::marking::HeaderDefinitions,
    true
);

new_endpoint!(
    get_atom_marks,
    Get,
    "/api/3/marking/marks/{atomId}",
    true,
    crate::marking::AtomMarks,
    true
);

new_endpoint!(
    post_mark,
    Post,
    "/api/3/marking/marks/{atomId}",
    true,
    Json,
    crate::marking::AtomMarks,
    crate::marking::SaveMarkRequest,
    true
);

new_endpoint!(
    get_mark_atoms,
    Get,
    "/api/3/marking/atoms",
    true,
    Vec<crate::marking::Atom>,
    true
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::marking::{Atom, AtomMarks, HeaderDefinitions, HeaderOptions, SaveMarkRequest};
    use utoipa::OpenApi;

    #[utoipa::path(
        post,
        path = "/atoms/{atomId}/headers",
        tag = "marking",
        security(("bearerAuth" = [])),
        params(
            (
                "atomId" = String,
                description = "Atom Id"
            )
        ),
        request_body(
            content = HeaderDefinitions,
            content_type = "application/json"
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = HeaderDefinitions
            )
        )
    )
    ]
    fn post_classification_header() {}

    #[utoipa::path(
        get,
        path = "/atom/{atomId}/headerOptions",
        tag = "marking",
        security(("bearerAuth" = [])),
        params(
            (
                "atomId" = String,
                description = "Atom Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = HeaderOptions
            )
        )
    )
    ]
    fn get_header_options() {}

    #[utoipa::path(
        get,
        path = "/atoms/{atomId}/headers",
        tag = "marking",
        security(("bearerAuth" = [])),
        params(
            (
                "atomId" = String,
                description = "Atom Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = HeaderDefinitions
            )
        )
    )
    ]
    fn get_marking_header_definitions() {}

    #[utoipa::path(
        get,
        path = "/marks/{atomId}",
        tag = "marking",
        security(("bearerAuth" = [])),
        params(
            (
                "atomId" = String,
                description = "Atom Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = AtomMarks
            )
        )
    )
    ]
    fn get_atom_marks() {}

    #[utoipa::path(
        post,
        path = "/marks/{atomId}",
        tag = "marking",
        security(("bearerAuth" = [])),
        params(
            (
                "atomId" = String,
                description = "Atom Id"
            )
        ),
        request_body(
            content = SaveMarkRequest,
            content_type = "application/json"
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = AtomMarks
            )
        )
    )
    ]
    fn post_mark() {}

    #[utoipa::path(
        get,
        path = "/atoms",
        tag = "marking",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<Atom>
            )
        )
    )
    ]
    fn get_mark_atoms() {}

    #[derive(OpenApi)]
    #[openapi(paths(
        post_classification_header,
        get_header_options,
        get_marking_header_definitions,
        get_atom_marks,
        post_mark,
        get_mark_atoms
    ))]
    pub struct MarkingApi;
}
