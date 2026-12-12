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
        Components, Content, ObjectBuilder, ResponseBuilder, SecurityRequirement, Type,
        path::{OperationBuilder, ParameterBuilder},
        request_body::RequestBodyBuilder,
        security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    },
};

use crate::endpoints::{ContentType, OpenAPIExtra::SkipDefaultResponse, OpenAPIRegistration};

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
            let mut tags: Vec<&str> = vec![];
            for extra in endpoint.config.extras {
                match extra {
                    SkipDefaultResponse => {}
                    super::OpenAPIExtra::Tag(x) => tags.push(x.to_owned()),
                }
            }

            let mut request_schemas = Vec::new();
            let request_schema = (endpoint.request)(&mut request_schemas); //TODO: fix () type not giving None() 

            let mut response_schemas = Vec::new();
            let response_schema = (endpoint.response)(&mut response_schemas); //TODO: fix () type not giving None() 

            let mut operation = OperationBuilder::new()
                .operation_id(Some(endpoint.name.to_string()))
                .deprecated(from_option_bool_to_option_deprecated(
                    endpoint.config.deprecated,
                ));

            if endpoint.use_request_body {
                let request_body = RequestBodyBuilder::new()
                    .description(endpoint.config.request_body_description)
                    .required(Some(from_bool_to_required(
                        endpoint.config.request_body_required,
                    )))
                    .content(
                        endpoint.content_type.to_http(),
                        Content::new(Some(request_schema)),
                    );

                operation = operation.request_body(Some(request_body.build()))
            }

            if !endpoint.config.extras.contains(&SkipDefaultResponse) {
                let response = ResponseBuilder::new()
                    .description(endpoint.config.response_description)
                    .content(
                        ContentType::Json.to_http(),
                        Content::new(Some(response_schema)),
                    );

                operation = operation.response("200", response.build());
            }

            for extra_response in endpoint.config.extra_responses {
                let response = ResponseBuilder::new()
                    .description(extra_response.response_description)
                    .content(
                        extra_response.content_type.to_http(),
                        Content::new(Some((extra_response.response)(&mut response_schemas))),
                    );

                operation = operation.response(extra_response.status_code, response.build());
            }

            for url_param in endpoint.url.url_params {
                match url_param {
                    super::Param::String(name) => {
                        operation = operation.parameter(
                            ParameterBuilder::new()
                                .name(name.to_owned())
                                .required(from_bool_to_required(true))
                                .parameter_in(utoipa::openapi::path::ParameterIn::Path)
                                .schema(Some(
                                    ObjectBuilder::new().schema_type(Type::String).build(),
                                )),
                        )
                    }
                    super::Param::I64(name) => {
                        operation = operation.parameter(
                            ParameterBuilder::new()
                                .name(name.to_owned())
                                .required(from_bool_to_required(true))
                                .parameter_in(utoipa::openapi::path::ParameterIn::Path)
                                .schema(Some(
                                    ObjectBuilder::new().schema_type(Type::Integer).build(),
                                )),
                        )
                    }
                    super::Param::Bool(name) => {
                        operation = operation.parameter(
                            ParameterBuilder::new()
                                .name(name.to_owned())
                                .required(from_bool_to_required(true))
                                .parameter_in(utoipa::openapi::path::ParameterIn::Path)
                                .schema(Some(
                                    ObjectBuilder::new().schema_type(Type::Boolean).build(),
                                )),
                        )
                    }
                }
            }

            for query_param in endpoint.url.query_params {
                match query_param {
                    super::Param::String(name) => {
                        operation = operation.parameter(
                            ParameterBuilder::new()
                                .name(name.to_owned())
                                .parameter_in(utoipa::openapi::path::ParameterIn::Query)
                                .required(from_bool_to_required(false))
                                .schema(Some(
                                    ObjectBuilder::new().schema_type(Type::String).build(),
                                )),
                        )
                    }
                    super::Param::I64(name) => {
                        operation = operation.parameter(
                            ParameterBuilder::new()
                                .name(name.to_owned())
                                .parameter_in(utoipa::openapi::path::ParameterIn::Query)
                                .required(from_bool_to_required(false))
                                .schema(Some(
                                    ObjectBuilder::new().schema_type(Type::Integer).build(),
                                )),
                        )
                    }
                    super::Param::Bool(name) => {
                        operation = operation.parameter(
                            ParameterBuilder::new()
                                .name(name.to_owned())
                                .parameter_in(utoipa::openapi::path::ParameterIn::Query)
                                .required(from_bool_to_required(false))
                                .schema(Some(
                                    ObjectBuilder::new().schema_type(Type::Boolean).build(),
                                )),
                        )
                    }
                }
            }

            if endpoint.auth {
                operation = operation.security(SecurityRequirement::new::<
                    std::string::String,
                    [String; 0],
                    String,
                >("bearerAuth".to_string(), []))
            }

            for tag in tags {
                operation = operation.tag(tag)
            }

            openapi.paths.add_path_operation(
                endpoint.url.path,
                endpoint.methods.into(),
                operation.build(),
            );

            components.schemas.extend(request_schemas);
            components.schemas.extend(response_schemas);
        }
    }
}

fn from_bool_to_required(value: bool) -> utoipa::openapi::Required {
    match value {
        true => utoipa::openapi::Required::True,
        false => utoipa::openapi::Required::False,
    }
}

fn from_bool_to_deprecated(value: bool) -> utoipa::openapi::Deprecated {
    match value {
        true => utoipa::openapi::Deprecated::True,
        false => utoipa::openapi::Deprecated::False,
    }
}

fn from_option_bool_to_option_deprecated(
    value: Option<bool>,
) -> Option<utoipa::openapi::Deprecated> {
    match value {
        Some(x) => Some(from_bool_to_deprecated(x)),
        None => None,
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
