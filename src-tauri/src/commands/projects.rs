use crate::db::{documents, projects, vectors};
use crate::errors::AppError;
use crate::services::{hnsw_index::with_hnsw_manager, storage};
use rusqlite::Connection;
use tauri::AppHandle;
use uuid::Uuid;

#[derive(serde::Deserialize)]
pub struct CreateProjectInput {
    pub name: String,
    pub description: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct UpdateProjectInput {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

#[tauri::command]
pub async fn create_project(
    input: CreateProjectInput,
    app_handle: AppHandle,
) -> Result<projects::Project, AppError> {
    let db_path = get_db_path(&app_handle)?;
    let conn = Connection::open(&db_path)
        .map_err(|e| AppError::Internal(format!("Failed to open database: {}", e)))?;

    projects::init_projects_table(&conn)?;

    let project = projects::Project {
        id: Uuid::new_v4().to_string(),
        name: input.name,
        description: input.description,
        created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    projects::insert_project(&conn, &project)?;
    Ok(project)
}

#[tauri::command]
pub async fn list_projects(app_handle: AppHandle) -> Result<Vec<projects::Project>, AppError> {
    let db_path = get_db_path(&app_handle)?;
    let conn = Connection::open(&db_path)
        .map_err(|e| AppError::Internal(format!("Failed to open database: {}", e)))?;

    projects::init_projects_table(&conn)?;
    projects::get_all_projects(&conn)
}

#[tauri::command]
pub async fn update_project(
    input: UpdateProjectInput,
    app_handle: AppHandle,
) -> Result<(), AppError> {
    let db_path = get_db_path(&app_handle)?;
    let conn = Connection::open(&db_path)
        .map_err(|e| AppError::Internal(format!("Failed to open database: {}", e)))?;

    projects::update_project(&conn, &input.id, &input.name, input.description.as_deref())?;
    Ok(())
}

#[tauri::command]
pub async fn delete_project(id: String, app_handle: AppHandle) -> Result<(), AppError> {
    let db_path = get_db_path(&app_handle)?;
    let conn = Connection::open(&db_path)
        .map_err(|e| AppError::Internal(format!("Failed to open database: {}", e)))?;

    let docs = documents::get_documents_by_project(&conn, &id)?;

    // Read the dimension before the chunks disappear (HNSW is rebuilt, not patched).
    let dimension = vectors::get_embedding_dimension_for_project(&conn, &id)?;

    for doc in &docs {
        vectors::delete_chunks_by_document(&conn, &doc.id)?;
        storage::remove_from_library(std::path::Path::new(&doc.library_path))?;
        documents::delete_document(&conn, &doc.id)?;
    }

    projects::delete_project(&conn, &id)?;

    if let Some(dimension) = dimension {
        let project_id = id.clone();
        let rebuild = with_hnsw_manager(|manager| {
            manager.rebuild_index(Some(project_id.as_str()), &conn, dimension)
        });
        if let Err(e) = rebuild.and_then(|r| r) {
            println!(
                "[HNSW] Warning: failed to rebuild index after deleting project: {}",
                e
            );
        }
    }

    Ok(())
}

fn get_db_path(app_handle: &AppHandle) -> Result<std::path::PathBuf, AppError> {
    crate::db::db_path(app_handle)
}
