use crate::{
    endpoints::macros::new_endpoint,
    marking::{Atom, AtomMarks, HeaderDefinitions, HeaderOptions, SaveMarkRequest},
};
use std::marker::PhantomData;

new_endpoint!(
    POST_CLASSIFICATION_HEADER_ENDPOINT,
    Post,
    "/api/3/marking/atoms/{atomId}/headers",
    true,
    HeaderDefinitions,
    HeaderDefinitions
);

new_endpoint!(
    GET_HEADER_OPTIONS_ENDPOINT,
    Get,
    "/api/3/marking/atom/{atomId}/headerOptions",
    true,
    HeaderOptions
);

new_endpoint!(
    GET_MARKING_HEADER_DEFINITIONS_ENDPOINT,
    Get,
    "/api/3/marking/atoms/{atomId}/headers",
    true,
    HeaderDefinitions
);

new_endpoint!(
    GET_ATOM_MARKS_ENDPOINT,
    Get,
    "/api/3/marking/marks/{atomId}",
    true,
    AtomMarks
);

new_endpoint!(
    POST_MARK_ENDPOINT,
    Post,
    "/api/3/marking/marks/{atomId}",
    true,
    AtomMarks,
    SaveMarkRequest
);

new_endpoint!(
    GET_MARK_ATOMS_ENDPOINT,
    Get,
    "/api/3/marking/atoms",
    true,
    Vec<Atom>
);
