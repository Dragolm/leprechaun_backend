use crate::api::budget::{Budget, Expense};
use crate::error::DBError;

pub trait DBService {
    fn create_budget(&self) -> Result<(), DBError>;
    fn delete_budget(&self) -> Result<(), DBError>;
    fn update_budget(&self) -> Result<(), DBError>;
    fn load_budget(&self) -> Result<Budget, DBError>;
    fn record_expense(&self) -> Result<(), DBError>;
    fn get_expenses(&self) -> Result<Vec<Expense>, DBError>;
    fn get_budget_list(&self) -> Result<Vec<String>, DBError>;
    fn modify_budget(&self) -> Result<(), DBError> {
        println!("feature not implemented");
        ()
    }
}
