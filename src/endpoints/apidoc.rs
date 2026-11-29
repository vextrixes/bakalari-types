use crate::endpoints::absence::openapi::{AbsenceApi, AbsenceTimetableApi};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Bakaláři API",
        version = "3.52.1",
    ),
    nest(
      (path = "/api/3/absence", api = AbsenceApi),
      (path = "/api/3/timetable", api = AbsenceTimetableApi),
    ),
    tags(
       (name = "absence", description = "Absence"),
    ),
    external_docs(
        url = "https://github.com/bakalari-api/bakalari-api-v3",
        description = "Bakaláři API verze 3"
    ),
 )]
pub struct ApiDoc;
