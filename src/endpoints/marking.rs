use crate::{
    endpoints::macros::new_endpoint,
    marking::{Atom, AtomMarks, HeaderDefinitions, HeaderOptions, SaveMarkRequest},
};
use std::marker::PhantomData;

new_endpoint!(
    POST_CLASSIFICATION_HEADER_ENDPOINT,
    Post,
    "/api/3/marking/atoms/{atomId}/headers",
    true,
    HeaderDefinitions,
    HeaderDefinitions
);

new_endpoint!(
    GET_HEADER_OPTIONS_ENDPOINT,
    Get,
    "/api/3/marking/atom/{atomId}/headerOptions",
    true,
    HeaderOptions
);

new_endpoint!(
    GET_MARKING_HEADER_DEFINITIONS_ENDPOINT,
    Get,
    "/api/3/marking/atoms/{atomId}/headers",
    true,
    HeaderDefinitions
);

new_endpoint!(
    GET_ATOM_MARKS_ENDPOINT,
    Get,
    "/api/3/marking/marks/{atomId}",
    true,
    AtomMarks
);

new_endpoint!(
    POST_MARK_ENDPOINT,
    Post,
    "/api/3/marking/marks/{atomId}",
    true,
    AtomMarks,
    SaveMarkRequest
);

new_endpoint!(
    GET_MARK_ATOMS_ENDPOINT,
    Get,
    "/api/3/marking/atoms",
    true,
    Vec<Atom>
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
