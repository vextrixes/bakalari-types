use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_substitutions,
    Get,
    "/api/3/substitutions",
    true,
    crate::substitutions::Substitutions,
    true
);

new_endpoint!(
    get_substitution_cycles,
    Get,
    "/api/3/substitutions/cycles",
    true,
    crate::substitutions::SubstitutionCycles,
    true
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::substitutions::{SubstitutionCycles, Substitutions};
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "",
        tag = "substitutions",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Substitutions
            )
        )
    )
    ]
    fn get_substitutions() {}

    #[utoipa::path(
        get,
        path = "/cycles",
        tag = "substitutions",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = SubstitutionCycles
            )
        )
    )
    ]
    fn get_substitution_cycles() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_substitutions, get_substitution_cycles))]
    pub struct SubstitutionsApi;
}
