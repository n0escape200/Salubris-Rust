#[derive(Debug)]
pub enum DatabaseError {
    Sqlite(rusqlite::Error),
    InvalidInput(&'static str),
    InvalidStoredData(&'static str),
    NotFound(&'static str),
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(error) => write!(formatter, "{error}"),
            Self::InvalidInput(message)
            | Self::InvalidStoredData(message)
            | Self::NotFound(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for DatabaseError {}

impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}
