use crate::{endpoints::macros::new_endpoint, events::Events};
use std::marker::PhantomData;

new_endpoint!(GET_EVENTS_ENDPOINT, Get, "/api/3/events", true, Events);

new_endpoint!(MY_EVENTS_ENDPOINT, Get, "/api/3/events/my", true, Events);
