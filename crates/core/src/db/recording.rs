use std::panic::Location;
use std::sync::{Arc, Mutex};

/// The queries a test request runs, which its test response counts.
#[derive(Clone, Debug, Default)]
pub struct RecordQueries(pub Arc<Mutex<Vec<RecordedQuery>>>);

/// A query that a test request ran.
#[derive(Clone, Debug)]
pub struct RecordedQuery {
    /// The SQL as sent, with placeholders and without bound values.
    pub sql: String,
    /// Where the application built the query.
    pub location: &'static Location<'static>,
}
