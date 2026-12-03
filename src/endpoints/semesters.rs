use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    get_certificate_terms,
    Get,
    "/api/3/marks/final",
    true,
    crate::semesters::CertificateTerms
);

new_endpoint!(
    get_pedagogical_measures,
    Get,
    "/api/3/marks/measures",
    true,
    crate::semesters::PedagogicalMeasures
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
