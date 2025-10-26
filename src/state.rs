use std::sync::Mutex;
use crate::models::Todo;

#[derive(Debug)]
pub struct AppState {
    pub todos: Mutex<Vec<Todo>>,
}
