use crate::endpoints::{
    absence::openapi::{AbsenceApi, AbsenceTimetableApi},
    authentication::openapi::AuthApi,
    classbook::openapi::ClassbookApi,
    events::openapi::EventsApi,
    gdpr::openapi::GdprApi,
    homeworks::openapi::HomeworksApi,
    marking::openapi::MarkingApi,
    marks::openapi::MarksApi,
    misc::openapi::MiscApi,
    payments::openapi::PaymentsApi,
    semesters::openapi::SemestersApi,
    subjects::openapi::SubjectsApi,
    substitutions::openapi::SubstitutionsApi,
    teaching::openapi::TeachingApi,
    timetable::openapi::TimetableApi,
    user::openapi::UserApi,
    web_modules::openapi::WebModulesApi,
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
      (path = "/", api = AuthApi),
      (path = "/api/3", api = ClassbookApi),
      (path = "/api/3/events", api = EventsApi),
      (path = "/api/3/gdpr", api = GdprApi),
      (path = "/api/3/homeworks", api = HomeworksApi),
      (path = "/api/3/marking", api = MarkingApi),
      (path = "/api/3/marks", api = MarksApi),
      (path = "/", api = MiscApi),
      (path = "/api/3/payments/", api = PaymentsApi),
      (path = "/api/3/marks", api = SemestersApi),
      (path = "/api/3/subjects", api = SubjectsApi),
      (path = "/api/3/substitutions", api = SubstitutionsApi),
      (path = "/api/3/subjects", api = TeachingApi),
      (path = "/api/3/timetable", api = TimetableApi),
      (path = "/api/3/user", api = UserApi),
      (path = "/api/3", api = WebModulesApi)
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
