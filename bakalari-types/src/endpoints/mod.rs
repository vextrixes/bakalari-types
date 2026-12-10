#![allow(ambiguous_glob_reexports)]

// mod absence;
// #[cfg(feature = "OpenAPI")]
// mod apidoc;
mod authentication;
// mod classbook;
#[allow(clippy::module_inception)]
mod endpoints;
// mod events;
// mod gdpr;
// mod homeworks;
// mod marking;
// mod marks;
// mod misc;
// mod payments;
// mod semesters;
// mod subjects;
// mod substitutions;
// mod teaching;
// mod timetable;
// mod user;
// mod web_modules;

// pub use absence::*;
// #[cfg(feature = "OpenAPI")]
// pub use apidoc::*;
// pub use authentication::*;
// pub use classbook::*;
pub use endpoints::*;
// pub use events::*;
// pub use gdpr::*;
// pub use homeworks::*;
// pub use marking::*;
// pub use marks::*;
// pub use misc::*;
// pub use payments::*;
// pub use semesters::*;
// pub use subjects::*;
// pub use substitutions::*;
// pub use teaching::*;
// pub use timetable::*;
// pub use user::*;
// pub use web_modules::*;
