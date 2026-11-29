use crate::endpoints::{
    absence::openapi::{AbsenceApi, AbsenceTimetableApi},
    authentication::openapi::AuthApi,
};
use utoipa::{
    Modify, OpenApi,
    openapi::{
        Components,
        security::{Http, HttpAuthScheme, SecurityScheme},
    },
};

#[derive(Default)]
struct BearerAddon;

impl Modify for BearerAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Components::new);

        components.add_security_scheme(
            "bearerAuth",
            SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Bakaláři API",
        version = "3.52.1",
    ),
    nest(
      (path = "/api/3/absence", api = AbsenceApi),
      (path = "/api/3/timetable", api = AbsenceTimetableApi),
      (path = "/", api = AuthApi)
    ),
    tags(
       (name = "absence", description = "Absence"),
    ),
    external_docs(
        url = "https://github.com/bakalari-api/bakalari-api-v3",
        description = "Bakaláři API verze 3"
    ),
    modifiers(&BearerAddon),
 )]
pub struct ApiDoc;
