use crate::{
    endpoints::macros::new_endpoint,
    gdpr::{Commissioners, Consents},
};
use std::marker::PhantomData;

new_endpoint!(
    POST_GDPR_OBJECTION_ENDPOINT,
    Post,
    "/api/3/gdpr/commissioner/send-objection",
    true,
    (),
    String
);

new_endpoint!(
    PUT_GDPR_CONSENT_REVOKE_ENDPOINT,
    Put,
    "/api/3/gdpr/consent/{id}/revoke-request",
    true,
    (),
    ()
);

new_endpoint!(
    PUT_GDPR_CONSENT_AGREE_ENDPOINT,
    Put,
    "/api/3/gdpr/consent/{id}/agree",
    true,
    (),
    ()
);

new_endpoint!(
    PUT_GDPR_CONSENT_DISAGREE_ENDPOINT,
    Put,
    "/api/3/gdpr/consent/{id}/disagree",
    true,
    (),
    ()
);

new_endpoint!(
    GET_GDPR_CONSENTS_COUNT_ENDPOINT,
    Get,
    "/api/3/gdpr/consents/person/new",
    true,
    i64
);

// unknown request type
new_endpoint!(
    POST_GDPR_REPORT_ENDPOINT,
    Post,
    "/api/3/gdpr/commissioner/send-report",
    true,
    (),
    ()
);

new_endpoint!(
    GET_GDPR_COMMISSIONERS_ENDPOINT,
    Get,
    "/api/3/gdpr/commissioners",
    true,
    Commissioners
);

new_endpoint!(
    GET_GDPR_CHILD_CONSENTS_ENDPOINT,
    Get,
    "/api/3/gdpr/consents/person/child",
    true,
    Consents
);

new_endpoint!(
    GET_GDPR_CONSENTS_ENDPOINT,
    Get,
    "/api/3/gdpr/consents/person",
    true,
    Consents
);
