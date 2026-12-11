// use crate::endpoints::{
//     absence::openapi::{AbsenceApi, AbsenceTimetableApi},
//     authentication::openapi::AuthApi,
//     classbook::openapi::ClassbookApi,
//     events::openapi::EventsApi,
//     gdpr::openapi::GdprApi,
//     homeworks::openapi::HomeworksApi,
//     marking::openapi::MarkingApi,
//     marks::openapi::MarksApi,
//     misc::openapi::MiscApi,
//     payments::openapi::PaymentsApi,
//     semesters::openapi::SemestersApi,
//     subjects::openapi::SubjectsApi,
//     substitutions::openapi::SubstitutionsApi,
//     teaching::openapi::TeachingApi,
//     timetable::openapi::TimetableApi,
//     user::openapi::UserApi,
//     web_modules::openapi::WebModulesApi,
// };
use utoipa::{
    Modify, OpenApi,
    openapi::{
        Components, Content, ResponseBuilder, SecurityRequirement,
        path::OperationBuilder,
        request_body::RequestBodyBuilder,
        security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    },
};

use crate::endpoints::{ContentType, OpenAPIRegistration};

#[derive(Default)]
struct BearerAddon;

impl Modify for BearerAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Components::new);

        components.add_security_scheme(
            "bearerAuth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

#[derive(Default)]
struct ApiRegistration;

impl Modify for ApiRegistration {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Components::new);

        for endpoint in inventory::iter::<OpenAPIRegistration> {
            let mut request_schemas = Vec::new();
            let request_schema = (endpoint.request)(&mut request_schemas); //TODO: fix () type not giving None() 

            let mut response_schemas = Vec::new();
            let response_schema = (endpoint.response)(&mut response_schemas); //TODO: fix () type not giving None() 

            let request_body = RequestBodyBuilder::new()
                .description(Some("TODO"))
                .required(Some(utoipa::openapi::Required::True))
                .content(
                    endpoint.content_type.to_http(),
                    Content::new(Some(request_schema)),
                )
                .build();

            let response = ResponseBuilder::new().description("TODO").content(
                ContentType::Json.to_http(),
                Content::new(Some(response_schema)),
            );

            let operation = match endpoint.auth {
                true => OperationBuilder::new()
                    .operation_id(Some(endpoint.name.to_string()))
                    .request_body(Some(request_body))
                    .response("200", response)
                    .security(SecurityRequirement::new::<
                        std::string::String,
                        [String; 0],
                        String,
                    >("bearerAuth".to_string(), []))
                    .build(),
                false => OperationBuilder::new()
                    .operation_id(Some(endpoint.name.to_string()))
                    .request_body(Some(request_body))
                    .response("200", response)
                    .build(),
            };

            openapi
                .paths
                .add_path_operation(endpoint.url.path, endpoint.methods.into(), operation);

            components.schemas.extend(request_schemas);
            components.schemas.extend(response_schemas);
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Bakaláři API",
        version = "3.52.1",
    ),
    // nest(
    //   (path = "/api/3/absence", api = AbsenceApi),
    //   (path = "/api/3/timetable", api = AbsenceTimetableApi),
    //   (path = "/", api = AuthApi),
    //   (path = "/api/3", api = ClassbookApi),
    //   (path = "/api/3/events", api = EventsApi),
    //   (path = "/api/3/gdpr", api = GdprApi),
    //   (path = "/api/3/homeworks", api = HomeworksApi),
    //   (path = "/api/3/marking", api = MarkingApi),
    //   (path = "/api/3/marks", api = MarksApi),
    //   (path = "/", api = MiscApi),
    //   (path = "/api/3/payments/", api = PaymentsApi),
    //   (path = "/api/3/marks", api = SemestersApi),
    //   (path = "/api/3/subjects", api = SubjectsApi),
    //   (path = "/api/3/substitutions", api = SubstitutionsApi),
    //   (path = "/api/3/subjects", api = TeachingApi),
    //   (path = "/api/3/timetable", api = TimetableApi),
    //   (path = "/api/3/user", api = UserApi),
    //   (path = "/api/3", api = WebModulesApi)
    // ),
    external_docs(
        url = "https://github.com/bakalari-api/bakalari-api-v3",
        description = "Bakaláři API verze 3"
    ),
    modifiers(&BearerAddon, &ApiRegistration),
 )]
pub struct ApiDoc;
