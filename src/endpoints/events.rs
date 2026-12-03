use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    get_events,
    Get,
    "/api/3/events",
    true,
    crate::events::Events
);

new_endpoint!(
    get_my_events,
    Get,
    "/api/3/events/my",
    true,
    crate::events::Events
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::events::Events;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "",
        tag = "events",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Events
            )
        )
    )
    ]
    fn get_events() {}

    #[utoipa::path(
        get,
        path = "/my",
        tag = "events",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Events
            )
        )
    )
    ]
    fn get_my_events() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_events, get_my_events))]
    pub struct EventsApi;
}
