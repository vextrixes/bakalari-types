use crate::{
    endpoints::macros::new_endpoint,
    semesters::{CertificateTerms, PedagogicalMeasures},
};
use std::marker::PhantomData;

new_endpoint!(
    GET_CERTIFICATE_TERMS_ENDPOINT,
    Get,
    "/api/3/marks/final",
    true,
    CertificateTerms
);

new_endpoint!(
    GET_PEDAGOGICAL_MEASURES_ENDPOINT,
    Get,
    "/api/3/marks/measures",
    true,
    PedagogicalMeasures
);
