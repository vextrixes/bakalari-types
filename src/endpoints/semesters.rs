use crate::{
    endpoints::macros::new_endpoint,
    semesters::{CertificateTerms, PedagogicalMeasures},
};
use std::marker::PhantomData;

new_endpoint!(
    GET_CERTIFICATE_TERMS_ENDPOINT,
    Get,
    "/api/3/marks/final",
    true,
    CertificateTerms
);

new_endpoint!(
    GET_PEDAGOGICAL_MEASURES_ENDPOINT,
    Get,
    "/api/3/marks/measures",
    true,
    PedagogicalMeasures
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::semesters::{CertificateTerms, PedagogicalMeasures};
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/final",
        tag = "semesters",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = CertificateTerms
            )
        )
    )
    ]
    fn get_certificate_terms() {}

    #[utoipa::path(
        get,
        path = "/measures",
        tag = "semesters",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = PedagogicalMeasures
            )
        )
    )
    ]
    fn get_pedagogical_measures() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_certificate_terms, get_pedagogical_measures))]
    pub struct SemestersApi;
}
