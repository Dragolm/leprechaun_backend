use std::{error::Error, fmt};

#[derive(Debug)]
pub enum BudgetError {
    NotFound(i32),
    InvalidAmount,
}

impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetError::NotFound(id) => write!(f, "budget ID not found"),
            BudgetError::InvalidAmount => write!(f, "Not a valid number"),
        }
    }
}

#[derive(Debug)]
pub enum DBError {
    SomeError,
}

impl fmt::Display for DBError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DBError::SomeError => write!(f, "DB errored idk why"),
        }
    }
}
