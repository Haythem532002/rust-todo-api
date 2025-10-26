use actix_web::{get, post, patch, delete, web, HttpResponse, Responder};
use uuid::Uuid;

use crate::{error::AppError, models::{CreateTodo, Todo, UpdateTodo}, state::AppState};


#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

#[get("/todos")]
pub async fn list_todos(state: web::Data<AppState>) -> Result<impl Responder, AppError> {
    let todos = state.todos.lock().map_err(|_| AppError::Internal)?;
    Ok(HttpResponse::Ok().json(&*todos))
}


#[get("/todos/{id}")]
pub async fn get_todo(
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let todos = state.todos.lock().map_err(|_| AppError::Internal)?;
    let found = todos.iter().find(|t| t.id == *id).cloned().ok_or(AppError::NotFound)?;
    Ok(HttpResponse::Ok().json(found))
}


#[post("/todos")]
pub async fn create_todo(
    state: web::Data<AppState>,
    payload: web::Json<CreateTodo>,
) -> Result<impl Responder, AppError> {
    if payload.title.trim().is_empty() {
        return Err(AppError::BadRequest("title must not be empty".into()));
    }

    let mut todos = state.todos.lock().map_err(|_| AppError::Internal)?;
    let todo = Todo { id: Uuid::new_v4(), title: payload.title.clone(), done: false };
    todos.push(todo.clone());
    Ok(HttpResponse::Created().json(todo))
}

#[patch("/todos/{id}")]
pub async fn update_todo(
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    payload: web::Json<UpdateTodo>,
) -> Result<impl Responder, AppError> {
    let mut todos = state.todos.lock().map_err(|_| AppError::Internal)?;
    let todo = todos.iter_mut().find(|t| t.id == *id).ok_or(AppError::NotFound)?;

    if let Some(title) = &payload.title {
        if title.trim().is_empty() {
            return Err(AppError::BadRequest("title must not be empty".into()));
        }
        todo.title = title.clone();
    }
    if let Some(done) = payload.done {
        todo.done = done;
    }
    Ok(HttpResponse::Ok().json(todo))
}

#[delete("/todos/{id}")]
pub async fn delete_todo(
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let mut todos = state.todos.lock().map_err(|_| AppError::Internal)?;
    let before = todos.len();
    todos.retain(|t| t.id != *id);
    if todos.len() == before { return Err(AppError::NotFound); }
    Ok(HttpResponse::NoContent().finish())
}