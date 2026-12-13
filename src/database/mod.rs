pub mod connection;
mod error;
mod models;

pub use error::DatabaseError;
pub use models::{Product, ScaleEntry};

#[cfg(test)]
mod tests;
