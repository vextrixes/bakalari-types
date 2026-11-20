use crate::{
    endpoints::macros::new_endpoint,
    substitutions::{SubstitutionCycles, Substitutions},
};
use std::marker::PhantomData;

new_endpoint!(
    GET_SUBSTITUTIONS_ENDPOINT,
    Get,
    "/api/3/substitutions",
    true,
    Substitutions
);

new_endpoint!(
    GET_SUBSTITUTION_CYCLES_ENDPOINT,
    Get,
    "/api/3/substitutions/cycles",
    true,
    SubstitutionCycles
);
