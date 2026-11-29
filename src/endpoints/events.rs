use crate::{endpoints::macros::new_endpoint, events::Events};
use std::marker::PhantomData;

new_endpoint!(GET_EVENTS_ENDPOINT, Get, "/api/3/events", true, Events);

new_endpoint!(MY_EVENTS_ENDPOINT, Get, "/api/3/events/my", true, Events);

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
