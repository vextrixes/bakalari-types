use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    post_gdpr_objection,
    Post,
    "/api/3/gdpr/commissioner/send-objection",
    true,
    (),
    String
);

new_endpoint!(
    put_gdpr_consent_revoke,
    Put,
    "/api/3/gdpr/consent/{id}/revoke-request",
    true,
    (),
    ()
);

new_endpoint!(
    put_gdpr_consent_agree,
    Put,
    "/api/3/gdpr/consent/{id}/agree",
    true,
    (),
    ()
);

new_endpoint!(
    put_gdpr_consent_disagree,
    Put,
    "/api/3/gdpr/consent/{id}/disagree",
    true,
    (),
    ()
);

new_endpoint!(
    get_gdpr_consents_count,
    Get,
    "/api/3/gdpr/consents/person/new",
    true,
    i64
);

// unknown request type
new_endpoint!(
    post_gdpr_report,
    Post,
    "/api/3/gdpr/commissioner/send-report",
    true,
    (),
    ()
);

new_endpoint!(
    get_gdpr_commissioners,
    Get,
    "/api/3/gdpr/commissioners",
    true,
    crate::gdpr::Commissioners
);

new_endpoint!(
    get_gdpr_child_consents,
    Get,
    "/api/3/gdpr/consents/person/child",
    true,
    crate::gdpr::Consents
);

new_endpoint!(
    get_gdpr_consents,
    Get,
    "/api/3/gdpr/consents/person",
    true,
    crate::gdpr::Consents
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::gdpr::{Commissioners, Consents};
    use utoipa::OpenApi;

    #[utoipa::path(
        post,
        path = "/commissioner/send-objection",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        request_body(
            content = String,
            content_type = "application/json"
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn post_gdpr_objection() {}

    #[utoipa::path(
        put,
        path = "/consent/{id}/revoke-request",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        params(
            (
                "id" = String,
                description = "Consent Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn put_gdpr_consent_revoke() {}

    #[utoipa::path(
        put,
        path = "/consent/{id}/agree",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        params(
            (
                "id" = String,
                description = "Consent Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn put_gdpr_consent_agree() {}

    #[utoipa::path(
        put,
        path = "/consent/{id}/disagree",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        params(
            (
                "id" = String,
                description = "Consent Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn put_gdpr_consent_disagree() {}

    #[utoipa::path(
        get,
        path = "/consents/person/new",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = i64
            )
        )
    )
    ]
    fn get_gdpr_consents_count() {}

    #[utoipa::path(
        post,
        path = "/commissioner/send-report",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn post_gdpr_report() {}

    #[utoipa::path(
        get,
        path = "/commissioners",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Commissioners
            )
        )
    )
    ]
    fn get_gdpr_commissioners() {}

    #[utoipa::path(
        get,
        path = "/consents/person/child",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Consents
            )
        )
    )
    ]
    fn get_gdpr_child_consents() {}

    #[utoipa::path(
        get,
        path = "/consents/person",
        tag = "gdpr",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Consents
            )
        )
    )
    ]
    fn get_gdpr_consents() {}

    #[derive(OpenApi)]
    #[openapi(paths(
        post_gdpr_objection,
        put_gdpr_consent_revoke,
        put_gdpr_consent_agree,
        put_gdpr_consent_disagree,
        get_gdpr_consents_count,
        post_gdpr_report,
        get_gdpr_commissioners,
        get_gdpr_child_consents,
        get_gdpr_consents
    ))]
    pub struct GdprApi;
}
