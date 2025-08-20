#[macro_use] extern crate rocket;

use rocket::serde::{Serialize, Deserialize, json::Json};
use std::sync::Mutex;
use rocket::State;

// === Task Structs ===
#[derive(Serialize, Deserialize, Clone)]
#[serde(crate = "rocket::serde")]
struct Task {
    id: u32,
    title: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct NewTask {
    title: String,
    description: String,
}

// === Global State ===
struct AppState {
    tasks: Mutex<Vec<Task>>,
}

// === Endpoints ===

// GET all tasks
#[get("/tasks")]
fn get_tasks(state: &State<AppState>) -> Json<Vec<Task>> {
    let tasks = state.tasks.lock().unwrap();
    Json(tasks.clone())
}

// POST new task
#[post("/tasks", format = "json", data = "<new_task>")]
fn create_task(state: &State<AppState>, new_task: Json<NewTask>) -> Json<Task> {
    let mut tasks = state.tasks.lock().unwrap();
    let id = (tasks.len() as u32) + 1;
    let task = Task {
        id,
        title: new_task.title.clone(),
        description: new_task.description.clone(),
    };
    tasks.push(task.clone());
    Json(task)
}

// PUT update task
#[put("/tasks/<id>", format = "json", data = "<new_task>")]
fn update_task(state: &State<AppState>, id: u32, new_task: Json<NewTask>) -> Option<Json<Task>> {
    let mut tasks = state.tasks.lock().unwrap();
    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
        task.title = new_task.title.clone();
        task.description = new_task.description.clone();
        return Some(Json(task.clone()));
    }
    None
}

// DELETE task
#[delete("/tasks/<id>")]
fn delete_task(state: &State<AppState>, id: u32) -> Option<Json<&'static str>> {
    let mut tasks = state.tasks.lock().unwrap();
    if let Some(pos) = tasks.iter().position(|t| t.id == id) {
        tasks.remove(pos);
        return Some(Json("Task deleted"));
    }
    None
}

// === Launch Rocket ===
#[launch]
fn rocket() -> _ {
    rocket::build()
        .manage(AppState {
            tasks: Mutex::new(Vec::new()),
        })
        .mount("/", routes![get_tasks, create_task, update_task, delete_task])
}
