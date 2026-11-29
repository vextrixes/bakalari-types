use crate::{
    endpoints::macros::new_endpoint,
    substitutions::{SubstitutionCycles, Substitutions},
};
use std::marker::PhantomData;

new_endpoint!(
    GET_SUBSTITUTIONS_ENDPOINT,
    Get,
    "/api/3/substitutions",
    true,
    Substitutions
);

new_endpoint!(
    GET_SUBSTITUTION_CYCLES_ENDPOINT,
    Get,
    "/api/3/substitutions/cycles",
    true,
    SubstitutionCycles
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
