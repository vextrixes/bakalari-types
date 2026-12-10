use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_permament_timetable,
    Get,
    "/api/3/timetable/permanent",
    true,
    crate::timetable::Timetable,
    true
);

new_endpoint!(
    get_permament_timetable_class,
    Get,
    "/api/3/timetable/permanent/class/{classId}",
    true,
    crate::timetable::Timetable,
    true
);

new_endpoint!(
    get_week_timetable,
    Get,
    "/api/3/timetable/actual",
    true,
    crate::timetable::Timetable,
    true
);

new_endpoint!(
    get_week_timetable_class,
    Get,
    "/api/3/timetable/actual/class/{classId}",
    true,
    crate::timetable::Timetable,
    true
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::timetable::Timetable;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/permanent",
        tag = "timetable",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Timetable
            )
        )
    )
    ]
    fn get_permanent_timetable() {}

    #[utoipa::path(
        get,
        path = "/permanent/class/{classId}",
        tag = "timetable",
        security(("bearerAuth" = [])),
        params(
            (
                "classId" = String,
                description = "Class Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Timetable
            )
        )
    )
    ]
    fn get_permanent_timetable_class() {}

    #[utoipa::path(
        get,
        path = "/actual",
        tag = "timetable",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Timetable
            )
        )
    )
    ]
    fn get_week_timetable() {}

    #[utoipa::path(
        get,
        path = "/actual/class/{classId}",
        tag = "timetable",
        security(("bearerAuth" = [])),
        params(
            (
                "classId" = String,
                description = "Class Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Timetable
            )
        )
    )
    ]
    fn get_week_timetable_class() {}

    #[derive(OpenApi)]
    #[openapi(paths(
        get_permanent_timetable,
        get_permanent_timetable_class,
        get_week_timetable,
        get_week_timetable_class
    ))]
    pub struct TimetableApi;
}
