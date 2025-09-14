// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::{DateTime, Utc};
use regex::Regex;
use rusqlite::{params, Connection, OptionalExtension, Result as SqliteResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

type AppResult<T> = Result<T, AppError>;

// Data structures matching the shared schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McrFile {
    pub id: String,
    pub filename: String,
    pub original_name: String,
    pub content: String,
    pub size: u64,
    pub format: String,
    pub version: Option<String>,
    pub project_id: Option<String>,
    pub user_id: String,
    pub analysis_status: String,
    pub validation_status: String,
    pub operations: Option<serde_json::Value>,
    pub estimated_runtime: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub file_id: String,
    pub pattern_type: String,
    pub description: String,
    pub impact: String,
    pub confidence: f64,
    pub suggestion: String,
    pub estimated_time_saving: Option<i32>,
    pub applied: bool,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comparison {
    pub id: String,
    pub original_file_id: String,
    pub modified_file_id: String,
    pub user_id: String,
    pub added_lines: i32,
    pub removed_lines: i32,
    pub modified_lines: i32,
    pub similarity: f64,
    pub differences: Option<serde_json::Value>,
    pub summary: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemLog {
    pub id: String,
    pub user_id: Option<String>,
    pub action: String,
    pub resource: String,
    pub resource_id: Option<String>,
    pub details: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analytics {
    pub total_files: i64,
    pub total_projects: i64,
    pub total_patterns_detected: i64,
    pub total_time_saved: i32,
    pub recent_activity: i64,
}

// Parsed operation structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedOperation {
    pub op_type: String,
    pub command: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub line_number: i32,
    pub coordinates: Option<Coordinates>,
    pub feed_rate: Option<f64>,
    pub spindle_speed: Option<f64>,
    pub tool_number: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coordinates {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedMCR {
    pub operations: Vec<ParsedOperation>,
    pub metadata: MCRMetadata,
    pub validation: ValidationResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCRMetadata {
    pub format: String,
    pub version: Option<String>,
    pub total_operations: i32,
    pub estimated_runtime: i32,
    pub operation_counts: HashMap<String, i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

// Database manager
pub struct DatabaseManager {
    conn: Arc<Mutex<Connection>>,
}

impl DatabaseManager {
    pub fn new(db_path: PathBuf) -> AppResult<Self> {
        let conn = Connection::open(db_path)?;
        let db = DatabaseManager {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.initialize_tables()?;
        db.ensure_mock_user()?;
        Ok(db)
    }

    fn initialize_tables(&self) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        
        // Users table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                username TEXT UNIQUE NOT NULL,
                email TEXT UNIQUE NOT NULL,
                password TEXT NOT NULL,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        // Projects table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                status TEXT NOT NULL DEFAULT 'active',
                user_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // MCR Files table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS mcr_files (
                id TEXT PRIMARY KEY,
                filename TEXT NOT NULL,
                original_name TEXT NOT NULL,
                content TEXT NOT NULL,
                size INTEGER NOT NULL,
                format TEXT NOT NULL,
                version TEXT,
                project_id TEXT,
                user_id TEXT NOT NULL,
                analysis_status TEXT NOT NULL DEFAULT 'pending',
                validation_status TEXT NOT NULL DEFAULT 'pending',
                operations TEXT,
                estimated_runtime INTEGER,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE,
                FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Patterns table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS patterns (
                id TEXT PRIMARY KEY,
                file_id TEXT NOT NULL,
                pattern_type TEXT NOT NULL,
                description TEXT NOT NULL,
                impact TEXT NOT NULL,
                confidence REAL NOT NULL,
                suggestion TEXT NOT NULL,
                estimated_time_saving INTEGER,
                applied INTEGER NOT NULL DEFAULT 0,
                metadata TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY(file_id) REFERENCES mcr_files(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Comparisons table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS comparisons (
                id TEXT PRIMARY KEY,
                original_file_id TEXT NOT NULL,
                modified_file_id TEXT NOT NULL,
                user_id TEXT NOT NULL,
                added_lines INTEGER NOT NULL DEFAULT 0,
                removed_lines INTEGER NOT NULL DEFAULT 0,
                modified_lines INTEGER NOT NULL DEFAULT 0,
                similarity REAL NOT NULL,
                differences TEXT,
                summary TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY(original_file_id) REFERENCES mcr_files(id) ON DELETE CASCADE,
                FOREIGN KEY(modified_file_id) REFERENCES mcr_files(id) ON DELETE CASCADE,
                FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // System logs table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS system_logs (
                id TEXT PRIMARY KEY,
                user_id TEXT,
                action TEXT NOT NULL,
                resource TEXT NOT NULL,
                resource_id TEXT,
                details TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        Ok(())
    }

    fn ensure_mock_user(&self) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        let user_exists: bool = conn
            .query_row(
                "SELECT 1 FROM users WHERE username = 'demo_user'",
                [],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);

        if !user_exists {
            let user_id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO users (id, username, email, password, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![user_id, "demo_user", "demo@example.com", "demo_password", now],
            )?;
        }
        Ok(())
    }

    pub fn get_mock_user_id(&self) -> AppResult<String> {
        let conn = self.conn.lock().unwrap();
        let user_id: String = conn.query_row(
            "SELECT id FROM users WHERE username = 'demo_user'",
            [],
            |row| row.get(0),
        )?;
        Ok(user_id)
    }

    // Project operations
    pub fn create_project(&self, name: String, description: Option<String>, user_id: String) -> AppResult<Project> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            "INSERT INTO projects (id, name, description, status, user_id, created_at, updated_at) 
             VALUES (?1, ?2, ?3, 'active', ?4, ?5, ?6)",
            params![id, name, description, user_id, now, now],
        )?;

        Ok(Project {
            id: id.clone(),
            name,
            description,
            status: "active".to_string(),
            user_id,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }

    pub fn get_projects_by_user(&self, user_id: &str) -> AppResult<Vec<Project>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, description, status, user_id, created_at, updated_at 
             FROM projects WHERE user_id = ?1 ORDER BY updated_at DESC"
        )?;
        
        let projects = stmt.query_map([user_id], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                user_id: row.get(4)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?).unwrap().with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?).unwrap().with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(projects)
    }

    pub fn update_project(&self, id: &str, name: Option<String>, description: Option<String>, status: Option<String>) -> AppResult<Project> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        
        // Get current project
        let mut current: Project = conn.query_row(
            "SELECT id, name, description, status, user_id, created_at, updated_at FROM projects WHERE id = ?1",
            [id],
            |row| Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                user_id: row.get(4)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?).unwrap().with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?).unwrap().with_timezone(&Utc),
            })
        )?;

        // Update fields
        if let Some(name) = name { current.name = name; }
        if let Some(description) = description { current.description = description; }
        if let Some(status) = status { current.status = status; }
        current.updated_at = Utc::now();

        conn.execute(
            "UPDATE projects SET name = ?1, description = ?2, status = ?3, updated_at = ?4 WHERE id = ?5",
            params![current.name, current.description, current.status, now, id],
        )?;

        Ok(current)
    }

    pub fn delete_project(&self, id: &str) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM projects WHERE id = ?1", [id])?;
        Ok(())
    }

    // MCR File operations
    pub fn create_mcr_file(&self, file_data: CreateMcrFileRequest) -> AppResult<McrFile> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            "INSERT INTO mcr_files (id, filename, original_name, content, size, format, project_id, user_id, analysis_status, validation_status, created_at, updated_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                id, file_data.filename, file_data.original_name, file_data.content, 
                file_data.size as i64, file_data.format, file_data.project_id, 
                file_data.user_id, file_data.analysis_status, file_data.validation_status, 
                now, now
            ],
        )?;

        Ok(McrFile {
            id: id.clone(),
            filename: file_data.filename,
            original_name: file_data.original_name,
            content: file_data.content,
            size: file_data.size,
            format: file_data.format,
            version: None,
            project_id: file_data.project_id,
            user_id: file_data.user_id,
            analysis_status: file_data.analysis_status,
            validation_status: file_data.validation_status,
            operations: None,
            estimated_runtime: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }

    pub fn get_mcr_files_by_user(&self, user_id: &str, project_id: Option<String>) -> AppResult<Vec<McrFile>> {
        let conn = self.conn.lock().unwrap();
        let (query, params): (String, Vec<String>) = if let Some(project_id) = project_id {
            (
                "SELECT id, filename, original_name, content, size, format, version, project_id, user_id, analysis_status, validation_status, operations, estimated_runtime, created_at, updated_at 
                 FROM mcr_files WHERE user_id = ?1 AND project_id = ?2 ORDER BY created_at DESC".to_string(),
                vec![user_id.to_string(), project_id]
            )
        } else {
            (
                "SELECT id, filename, original_name, content, size, format, version, project_id, user_id, analysis_status, validation_status, operations, estimated_runtime, created_at, updated_at 
                 FROM mcr_files WHERE user_id = ?1 ORDER BY created_at DESC".to_string(),
                vec![user_id.to_string()]
            )
        };

        let mut stmt = conn.prepare(&query)?;
        let files = stmt.query_map(rusqlite::params_from_iter(params), |row| {
            Ok(McrFile {
                id: row.get(0)?,
                filename: row.get(1)?,
                original_name: row.get(2)?,
                content: row.get(3)?,
                size: row.get::<_, i64>(4)? as u64,
                format: row.get(5)?,
                version: row.get(6)?,
                project_id: row.get(7)?,
                user_id: row.get(8)?,
                analysis_status: row.get(9)?,
                validation_status: row.get(10)?,
                operations: row.get::<_, Option<String>>(11)?.map(|s| serde_json::from_str(&s).unwrap_or(serde_json::Value::Null)),
                estimated_runtime: row.get(12)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(13)?).unwrap().with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?).unwrap().with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(files)
    }

    pub fn get_mcr_file(&self, id: &str) -> AppResult<Option<McrFile>> {
        let conn = self.conn.lock().unwrap();
        let file = conn.query_row(
            "SELECT id, filename, original_name, content, size, format, version, project_id, user_id, analysis_status, validation_status, operations, estimated_runtime, created_at, updated_at 
             FROM mcr_files WHERE id = ?1",
            [id],
            |row| Ok(McrFile {
                id: row.get(0)?,
                filename: row.get(1)?,
                original_name: row.get(2)?,
                content: row.get(3)?,
                size: row.get::<_, i64>(4)? as u64,
                format: row.get(5)?,
                version: row.get(6)?,
                project_id: row.get(7)?,
                user_id: row.get(8)?,
                analysis_status: row.get(9)?,
                validation_status: row.get(10)?,
                operations: row.get::<_, Option<String>>(11)?.map(|s| serde_json::from_str(&s).unwrap_or(serde_json::Value::Null)),
                estimated_runtime: row.get(12)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(13)?).unwrap().with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?).unwrap().with_timezone(&Utc),
            })
        ).optional()?;
        
        Ok(file)
    }

    pub fn update_mcr_file(&self, id: &str, updates: UpdateMcrFileRequest) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        
        let mut set_clauses = Vec::new();
        let mut params = Vec::new();
        
        if let Some(analysis_status) = updates.analysis_status {
            set_clauses.push("analysis_status = ?");
            params.push(analysis_status);
        }
        if let Some(validation_status) = updates.validation_status {
            set_clauses.push("validation_status = ?");
            params.push(validation_status);
        }
        if let Some(operations) = updates.operations {
            set_clauses.push("operations = ?");
            params.push(serde_json::to_string(&operations)?);
        }
        if let Some(estimated_runtime) = updates.estimated_runtime {
            set_clauses.push("estimated_runtime = ?");
            params.push(estimated_runtime.to_string());
        }
        
        set_clauses.push("updated_at = ?");
        params.push(now);
        params.push(id.to_string());
        
        let query = format!("UPDATE mcr_files SET {} WHERE id = ?", set_clauses.join(", "));
        conn.execute(&query, rusqlite::params_from_iter(params))?;
        
        Ok(())
    }

    // Pattern operations
    pub fn create_pattern(&self, pattern_data: CreatePatternRequest) -> AppResult<Pattern> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            "INSERT INTO patterns (id, file_id, pattern_type, description, impact, confidence, suggestion, estimated_time_saving, applied, metadata, created_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                id, pattern_data.file_id, pattern_data.pattern_type, pattern_data.description,
                pattern_data.impact, pattern_data.confidence, pattern_data.suggestion,
                pattern_data.estimated_time_saving,
                if pattern_data.applied { 1 } else { 0 },
                pattern_data.metadata.map(|m| serde_json::to_string(&m).unwrap_or_default()),
                now
            ],
        )?;

        Ok(Pattern {
            id: id.clone(),
            file_id: pattern_data.file_id,
            pattern_type: pattern_data.pattern_type,
            description: pattern_data.description,
            impact: pattern_data.impact,
            confidence: pattern_data.confidence,
            suggestion: pattern_data.suggestion,
            estimated_time_saving: pattern_data.estimated_time_saving,
            applied: pattern_data.applied,
            metadata: pattern_data.metadata,
            created_at: Utc::now(),
        })
    }

    pub fn get_patterns_by_file(&self, file_id: &str) -> AppResult<Vec<Pattern>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, file_id, pattern_type, description, impact, confidence, suggestion, estimated_time_saving, applied, metadata, created_at 
             FROM patterns WHERE file_id = ?1 ORDER BY created_at DESC"
        )?;
        
        let patterns = stmt.query_map([file_id], |row| {
            Ok(Pattern {
                id: row.get(0)?,
                file_id: row.get(1)?,
                pattern_type: row.get(2)?,
                description: row.get(3)?,
                impact: row.get(4)?,
                confidence: row.get(5)?,
                suggestion: row.get(6)?,
                estimated_time_saving: row.get(7)?,
                applied: row.get::<_, i32>(8)? == 1,
                metadata: row.get::<_, Option<String>>(9)?.map(|s| serde_json::from_str(&s).unwrap_or(serde_json::Value::Null)),
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(10)?).unwrap().with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(patterns)
    }

    // System log operations
    pub fn create_system_log(&self, log_data: CreateSystemLogRequest) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        
        conn.execute(
            "INSERT INTO system_logs (id, user_id, action, resource, resource_id, details, created_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id, log_data.user_id, log_data.action, log_data.resource,
                log_data.resource_id,
                log_data.details.map(|d| serde_json::to_string(&d).unwrap_or_default()),
                now
            ],
        )?;
        
        Ok(())
    }

    pub fn get_system_logs_by_user(&self, user_id: &str) -> AppResult<Vec<SystemLog>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, user_id, action, resource, resource_id, details, created_at 
             FROM system_logs WHERE user_id = ?1 ORDER BY created_at DESC LIMIT 100"
        )?;
        
        let logs = stmt.query_map([user_id], |row| {
            Ok(SystemLog {
                id: row.get(0)?,
                user_id: row.get(1)?,
                action: row.get(2)?,
                resource: row.get(3)?,
                resource_id: row.get(4)?,
                details: row.get::<_, Option<String>>(5)?.map(|s| serde_json::from_str(&s).unwrap_or(serde_json::Value::Null)),
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?).unwrap().with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(logs)
    }

    // Analytics
    pub fn get_analytics(&self, user_id: &str) -> AppResult<Analytics> {
        let conn = self.conn.lock().unwrap();
        
        let total_files: i64 = conn.query_row(
            "SELECT COUNT(*) FROM mcr_files WHERE user_id = ?1",
            [user_id],
            |row| row.get(0),
        )?;
        
        let total_projects: i64 = conn.query_row(
            "SELECT COUNT(*) FROM projects WHERE user_id = ?1",
            [user_id],
            |row| row.get(0),
        )?;
        
        let total_patterns_detected: i64 = conn.query_row(
            "SELECT COUNT(*) FROM patterns WHERE file_id IN (SELECT id FROM mcr_files WHERE user_id = ?1)",
            [user_id],
            |row| row.get(0),
        )?;
        
        let total_time_saved: i32 = conn.query_row(
            "SELECT COALESCE(SUM(estimated_time_saving), 0) FROM patterns WHERE file_id IN (SELECT id FROM mcr_files WHERE user_id = ?1)",
            [user_id],
            |row| row.get(0),
        )?;
        
        let recent_activity: i64 = conn.query_row(
            "SELECT COUNT(*) FROM system_logs WHERE user_id = ?1 AND created_at > datetime('now', '-7 days')",
            [user_id],
            |row| row.get(0),
        )?;
        
        Ok(Analytics {
            total_files,
            total_projects,
            total_patterns_detected,
            total_time_saved,
            recent_activity,
        })
    }
}

// Request structures
#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMcrFileRequest {
    pub filename: String,
    pub original_name: String,
    pub content: String,
    pub size: u64,
    pub format: String,
    pub project_id: Option<String>,
    pub user_id: String,
    pub analysis_status: String,
    pub validation_status: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMcrFileRequest {
    pub analysis_status: Option<String>,
    pub validation_status: Option<String>,
    pub operations: Option<serde_json::Value>,
    pub estimated_runtime: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePatternRequest {
    pub file_id: String,
    pub pattern_type: String,
    pub description: String,
    pub impact: String,
    pub confidence: f64,
    pub suggestion: String,
    pub estimated_time_saving: Option<i32>,
    pub applied: bool,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSystemLogRequest {
    pub user_id: Option<String>,
    pub action: String,
    pub resource: String,
    pub resource_id: Option<String>,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct ImportNativeFilesRequest {
    pub files: Vec<FileInfo>,
    pub project_id: Option<String>,
    pub auto_analysis: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FileInfo {
    pub path: String,
    pub filename: String,
    pub content: String,
    pub size: u64,
}

#[derive(Debug, Deserialize)]
pub struct OptimizationOptions {
    pub minimize_time: bool,
    pub reduce_tool_changes: bool,
    pub optimize_paths: bool,
    pub improve_material_usage: bool,
    pub machine_type: String,
    pub material: String,
    pub max_spindle_speed: f64,
    pub max_feed_rate: f64,
    pub safety_factor: String,
}

#[derive(Debug, Serialize)]
pub struct OptimizationResult {
    pub optimized_content: String,
    pub improvements: Vec<OptimizationImprovement>,
    pub metrics: OptimizationMetrics,
}

#[derive(Debug, Serialize)]
pub struct OptimizationImprovement {
    pub improvement_type: String,
    pub description: String,
    pub time_saving: f64,
}

#[derive(Debug, Serialize)]
pub struct OptimizationMetrics {
    pub original_runtime: i32,
    pub optimized_runtime: i32,
    pub time_saved: i32,
    pub efficiency_gain: f64,
}

// MCR Parser implementation
pub struct MCRParser;

impl MCRParser {
    pub fn parse(content: &str, filename: &str) -> ParsedMCR {
        let lines: Vec<&str> = content
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty() && !line.starts_with(';') && !line.starts_with('('))
            .collect();

        let mut operations = Vec::new();
        let mut operation_counts = HashMap::new();
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        for (line_num, line) in lines.iter().enumerate() {
            match Self::parse_line(line, line_num as i32 + 1) {
                Ok(Some(operation)) => {
                    let count = operation_counts.entry(operation.op_type.clone()).or_insert(0);
                    *count += 1;
                    operations.push(operation);
                }
                Ok(None) => {} // Skip
                Err(err) => errors.push(format!("Line {}: {}", line_num + 1, err)),
            }
        }

        let estimated_runtime = Self::calculate_estimated_runtime(&operations);
        let format = Self::detect_format(filename, content);

        ParsedMCR {
            operations,
            metadata: MCRMetadata {
                format,
                version: None,
                total_operations: operations.len() as i32,
                estimated_runtime,
                operation_counts,
            },
            validation: ValidationResult {
                is_valid: errors.is_empty(),
                errors,
                warnings,
            },
        }
    }

    fn parse_line(line: &str, line_number: i32) -> Result<Option<ParsedOperation>, String> {
        let line = line.trim().to_uppercase();
        if line.is_empty() {
            return Ok(None);
        }

        let mut parameters = HashMap::new();
        let mut coordinates = None;

        // Extract G/M code command
        let command_regex = Regex::new(r"^([GM]\d+)").unwrap();
        let command = if let Some(caps) = command_regex.captures(&line) {
            caps.get(1).unwrap().as_str().to_string()
        } else if line.starts_with('T') {
            return Ok(Some(ParsedOperation {
                op_type: "tool_change".to_string(),
                command: line.clone(),
                parameters,
                line_number,
                coordinates: None,
                feed_rate: None,
                spindle_speed: None,
                tool_number: Self::extract_tool_number(&line),
            }));
        } else {
            return Err("Unknown command format".to_string());
        };

        // Extract parameters
        let param_regex = Regex::new(r"([A-Z])([+-]?\d+\.?\d*)").unwrap();
        let mut coords = Coordinates { x: None, y: None, z: None };
        let mut feed_rate = None;
        let mut spindle_speed = None;
        let mut tool_number = None;

        for caps in param_regex.captures_iter(&line) {
            let param = caps.get(1).unwrap().as_str();
            let value: f64 = caps.get(2).unwrap().as_str().parse().unwrap_or(0.0);
            
            parameters.insert(param.to_string(), serde_json::Value::Number(serde_json::Number::from_f64(value).unwrap()));

            match param {
                "X" => coords.x = Some(value),
                "Y" => coords.y = Some(value),
                "Z" => coords.z = Some(value),
                "F" => feed_rate = Some(value),
                "S" => spindle_speed = Some(value),
                "T" => tool_number = Some(value as i32),
                _ => {}
            }
        }

        if coords.x.is_some() || coords.y.is_some() || coords.z.is_some() {
            coordinates = Some(coords);
        }

        let op_type = Self::determine_operation_type(&command, &coordinates);

        Ok(Some(ParsedOperation {
            op_type,
            command: line,
            parameters,
            line_number,
            coordinates,
            feed_rate,
            spindle_speed,
            tool_number,
        }))
    }

    fn determine_operation_type(command: &str, coordinates: &Option<Coordinates>) -> String {
        match command {
            "G00" => "movement".to_string(),
            "G01" => {
                if let Some(coords) = coordinates {
                    if coords.z.is_some() && coords.z.unwrap() < 0.0 {
                        if coords.x.is_some() || coords.y.is_some() {
                            "cutting".to_string()
                        } else {
                            "drilling".to_string()
                        }
                    } else {
                        "movement".to_string()
                    }
                } else {
                    "movement".to_string()
                }
            }
            "G02" | "G03" => "milling".to_string(),
            "G81" | "G82" | "G83" | "G84" | "G85" => "drilling".to_string(),
            "M03" | "M04" | "M05" | "M06" => "speed_change".to_string(),
            _ => "movement".to_string(),
        }
    }

    fn extract_tool_number(line: &str) -> Option<i32> {
        let tool_regex = Regex::new(r"T(\d+)").unwrap();
        if let Some(caps) = tool_regex.captures(line) {
            caps.get(1).unwrap().as_str().parse().ok()
        } else {
            None
        }
    }

    fn calculate_estimated_runtime(operations: &[ParsedOperation]) -> i32 {
        let mut total_time = 0.0; // in minutes
        
        for operation in operations {
            let operation_time = match operation.op_type.as_str() {
                "drilling" => 0.5,
                "milling" => 1.0,
                "cutting" => 0.8,
                "tool_change" => 2.0,
                "movement" => 0.1,
                "speed_change" => 0.05,
                _ => 0.02,
            };
            total_time += operation_time;
        }

        total_time.round() as i32
    }

    fn detect_format(filename: &str, content: &str) -> String {
        let extension = filename.split('.').last().unwrap_or("").to_lowercase();
        match extension.as_str() {
            "mcr" => "MCR".to_string(),
            "gcode" | "nc" => "G-Code".to_string(),
            _ => {
                if content.contains("MCR") {
                    "MCR".to_string()
                } else if content.contains("G90") || content.contains("G91") {
                    "G-Code".to_string()
                } else {
                    "Unknown".to_string()
                }
            }
        }
    }
}

// Pattern detection
pub struct PatternDetectionEngine;

impl PatternDetectionEngine {
    pub fn detect_patterns(parsed: &ParsedMCR) -> Vec<CreatePatternRequest> {
        let mut patterns = Vec::new();
        
        // Detect redundant tool changes
        patterns.extend(Self::detect_redundant_tool_changes(&parsed.operations));
        
        // Detect inefficient paths
        patterns.extend(Self::detect_inefficient_paths(&parsed.operations));
        
        // Detect suboptimal speed/feeds
        patterns.extend(Self::detect_suboptimal_speed_feeds(&parsed.operations));
        
        patterns
    }

    fn detect_redundant_tool_changes(operations: &[ParsedOperation]) -> Vec<CreatePatternRequest> {
        let tool_changes: Vec<&ParsedOperation> = operations
            .iter()
            .filter(|op| op.op_type == "tool_change")
            .collect();

        if tool_changes.len() > 1 {
            let mut redundant_count = 0;
            let mut current_tool = None;

            for tool_change in &tool_changes {
                if let Some(tool_num) = tool_change.tool_number {
                    if Some(tool_num) == current_tool {
                        redundant_count += 1;
                    }
                    current_tool = Some(tool_num);
                }
            }

            if redundant_count > 0 {
                return vec![CreatePatternRequest {
                    file_id: String::new(), // Will be set by caller
                    pattern_type: "redundant_tool_changes".to_string(),
                    description: format!("Found {} redundant tool changes", redundant_count),
                    impact: if redundant_count > 3 { "high" } else { "medium" }.to_string(),
                    confidence: 85.0,
                    suggestion: "Remove unnecessary tool changes to reduce cycle time".to_string(),
                    estimated_time_saving: Some(redundant_count * 2),
                    applied: false,
                    metadata: Some(serde_json::json!({
                        "redundant_changes": redundant_count,
                        "total_tool_changes": tool_changes.len()
                    })),
                }];
            }
        }

        Vec::new()
    }

    fn detect_inefficient_paths(operations: &[ParsedOperation]) -> Vec<CreatePatternRequest> {
        let movement_ops: Vec<&ParsedOperation> = operations
            .iter()
            .filter(|op| op.op_type == "movement" && op.coordinates.is_some())
            .collect();

        if movement_ops.len() > 3 {
            let mut total_distance = 0.0;
            let mut prev_coords = None;

            for op in &movement_ops {
                if let (Some(coords), Some(prev)) = (&op.coordinates, prev_coords) {
                    let distance = ((coords.x.unwrap_or(0.0) - prev.0).powi(2) +
                                   (coords.y.unwrap_or(0.0) - prev.1).powi(2) +
                                   (coords.z.unwrap_or(0.0) - prev.2).powi(2)).sqrt();
                    total_distance += distance;
                }
                
                if let Some(coords) = &op.coordinates {
                    prev_coords = Some((coords.x.unwrap_or(0.0), coords.y.unwrap_or(0.0), coords.z.unwrap_or(0.0)));
                }
            }

            if total_distance > 100.0 {
                return vec![CreatePatternRequest {
                    file_id: String::new(),
                    pattern_type: "inefficient_path_sequence".to_string(),
                    description: "Tool path can be optimized for reduced travel time".to_string(),
                    impact: "medium".to_string(),
                    confidence: 70.0,
                    suggestion: "Reorder operations to minimize tool travel distance".to_string(),
                    estimated_time_saving: Some(5),
                    applied: false,
                    metadata: Some(serde_json::json!({
                        "total_distance": total_distance.round(),
                        "movement_operations": movement_ops.len()
                    })),
                }];
            }
        }

        Vec::new()
    }

    fn detect_suboptimal_speed_feeds(operations: &[ParsedOperation]) -> Vec<CreatePatternRequest> {
        let machining_ops: Vec<&ParsedOperation> = operations
            .iter()
            .filter(|op| matches!(op.op_type.as_str(), "drilling" | "milling" | "cutting"))
            .collect();

        if !machining_ops.is_empty() {
            let mut low_speed_count = 0;
            let mut low_feed_count = 0;

            for op in &machining_ops {
                if let Some(speed) = op.spindle_speed {
                    if speed < 1000.0 {
                        low_speed_count += 1;
                    }
                }
                if let Some(feed) = op.feed_rate {
                    if feed < 200.0 {
                        low_feed_count += 1;
                    }
                }
            }

            let total_ops = machining_ops.len();
            if low_speed_count > total_ops / 3 || low_feed_count > total_ops / 3 {
                return vec![CreatePatternRequest {
                    file_id: String::new(),
                    pattern_type: "suboptimal_speed_feeds".to_string(),
                    description: "Cutting speeds and feed rates can be optimized".to_string(),
                    impact: "medium".to_string(),
                    confidence: 75.0,
                    suggestion: "Increase spindle speeds and feed rates for better efficiency".to_string(),
                    estimated_time_saving: Some(3),
                    applied: false,
                    metadata: Some(serde_json::json!({
                        "low_speed_operations": low_speed_count,
                        "low_feed_operations": low_feed_count,
                        "total_machining_operations": total_ops
                    })),
                }];
            }
        }

        Vec::new()
    }
}

// Optimization engine
pub struct OptimizationEngine;

impl OptimizationEngine {
    pub fn optimize(content: &str, filename: &str, options: OptimizationOptions) -> OptimizationResult {
        let parsed = MCRParser::parse(content, filename);
        let mut improvements = Vec::new();
        let original_runtime = parsed.metadata.estimated_runtime;
        
        // Simple optimization: remove redundant tool changes
        let optimized_content = if options.reduce_tool_changes {
            let optimized = Self::remove_redundant_tool_changes(content);
            if optimized != content {
                improvements.push(OptimizationImprovement {
                    improvement_type: "tool_change_optimization".to_string(),
                    description: "Removed redundant tool changes".to_string(),
                    time_saving: 2.0,
                });
            }
            optimized
        } else {
            content.to_string()
        };

        let optimized_parsed = MCRParser::parse(&optimized_content, filename);
        let optimized_runtime = optimized_parsed.metadata.estimated_runtime;
        let time_saved = original_runtime - optimized_runtime;
        let efficiency_gain = if original_runtime > 0 {
            (time_saved as f64 / original_runtime as f64) * 100.0
        } else {
            0.0
        };

        OptimizationResult {
            optimized_content,
            improvements,
            metrics: OptimizationMetrics {
                original_runtime,
                optimized_runtime,
                time_saved,
                efficiency_gain,
            },
        }
    }

    fn remove_redundant_tool_changes(content: &str) -> String {
        let lines: Vec<&str> = content.lines().collect();
        let mut result = Vec::new();
        let mut current_tool = None;

        for line in lines {
            let trimmed = line.trim().to_uppercase();
            if trimmed.starts_with('T') {
                if let Some(tool_num) = Self::extract_tool_number(&trimmed) {
                    if Some(tool_num) != current_tool {
                        result.push(line.to_string());
                        current_tool = Some(tool_num);
                    }
                } else {
                    result.push(line.to_string());
                }
            } else {
                result.push(line.to_string());
            }
        }

        result.join("\n")
    }

    fn extract_tool_number(line: &str) -> Option<i32> {
        let tool_regex = Regex::new(r"T(\d+)").unwrap();
        if let Some(caps) = tool_regex.captures(line) {
            caps.get(1).unwrap().as_str().parse().ok()
        } else {
            None
        }
    }
}

// Comparison engine
pub struct ComparisonEngine;

impl ComparisonEngine {
    pub fn compare(original_content: &str, modified_content: &str) -> serde_json::Value {
        let original_lines: Vec<&str> = original_content.lines().collect();
        let modified_lines: Vec<&str> = modified_content.lines().collect();
        
        let mut added_lines = 0;
        let mut removed_lines = 0;
        let mut modified_lines = 0;
        let mut differences = Vec::new();

        let max_len = original_lines.len().max(modified_lines.len());
        let min_len = original_lines.len().min(modified_lines.len());

        for i in 0..min_len {
            if original_lines[i] != modified_lines[i] {
                modified_lines += 1;
                differences.push(serde_json::json!({
                    "type": "modified",
                    "line_number": i + 1,
                    "original": original_lines[i],
                    "modified": modified_lines[i]
                }));
            }
        }

        if original_lines.len() > modified_lines.len() {
            removed_lines = original_lines.len() - modified_lines.len();
        } else if modified_lines.len() > original_lines.len() {
            added_lines = modified_lines.len() - original_lines.len();
        }

        let total_lines = max_len as f64;
        let unchanged_lines = min_len - modified_lines;
        let similarity = if total_lines > 0.0 {
            (unchanged_lines as f64 / total_lines) * 100.0
        } else {
            100.0
        };

        serde_json::json!({
            "added_lines": added_lines,
            "removed_lines": removed_lines,
            "modified_lines": modified_lines,
            "similarity": similarity,
            "differences": differences,
            "summary": format!("Files have {:.1}% similarity", similarity)
        })
    }
}

// Tauri command implementations
#[tauri::command]
async fn get_projects(db: tauri::State<'_, Arc<DatabaseManager>>) -> Result<Vec<Project>, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    db.get_projects_by_user(&user_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_project(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    project_data: CreateProjectRequest,
) -> Result<Project, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    let project = db.create_project(project_data.name, project_data.description, user_id.clone()).map_err(|e| e.to_string())?;
    
    db.create_system_log(CreateSystemLogRequest {
        user_id: Some(user_id),
        action: "create".to_string(),
        resource: "project".to_string(),
        resource_id: Some(project.id.clone()),
        details: Some(serde_json::json!({ "name": project.name })),
    }).map_err(|e| e.to_string())?;
    
    Ok(project)
}

#[tauri::command]
async fn update_project(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    id: String,
    updates: UpdateProjectRequest,
) -> Result<Project, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    let project = db.update_project(&id, updates.name, updates.description, updates.status).map_err(|e| e.to_string())?;
    
    db.create_system_log(CreateSystemLogRequest {
        user_id: Some(user_id),
        action: "update".to_string(),
        resource: "project".to_string(),
        resource_id: Some(id),
        details: Some(serde_json::json!({ "changes": updates })),
    }).map_err(|e| e.to_string())?;
    
    Ok(project)
}

#[tauri::command]
async fn delete_project(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    id: String,
) -> Result<(), String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    db.delete_project(&id).map_err(|e| e.to_string())?;
    
    db.create_system_log(CreateSystemLogRequest {
        user_id: Some(user_id),
        action: "delete".to_string(),
        resource: "project".to_string(),
        resource_id: Some(id),
        details: Some(serde_json::json!({})),
    }).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
async fn get_mcr_files(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    project_id: Option<String>,
) -> Result<Vec<McrFile>, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    db.get_mcr_files_by_user(&user_id, project_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mcr_file(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    id: String,
) -> Result<Option<McrFile>, String> {
    db.get_mcr_file(&id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn import_mcr_files_native(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    request: ImportNativeFilesRequest,
) -> Result<Vec<McrFile>, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    let mut imported_files = Vec::new();

    for file_info in request.files {
        let format = file_info.filename.split('.').last().unwrap_or("unknown").to_lowercase();
        
        let file_data = CreateMcrFileRequest {
            filename: file_info.filename.clone(),
            original_name: file_info.filename.clone(),
            content: file_info.content,
            size: file_info.size,
            format,
            project_id: request.project_id.clone(),
            user_id: user_id.clone(),
            analysis_status: if request.auto_analysis { "queued".to_string() } else { "pending".to_string() },
            validation_status: "pending".to_string(),
        };

        let saved_file = db.create_mcr_file(file_data).map_err(|e| e.to_string())?;

        // Auto-analyze if requested
        if request.auto_analysis {
            let _ = analyze_mcr_file_internal(&db, &saved_file.id).await;
        }

        // Log the import
        db.create_system_log(CreateSystemLogRequest {
            user_id: Some(user_id.clone()),
            action: "import_native".to_string(),
            resource: "mcr_file".to_string(),
            resource_id: Some(saved_file.id.clone()),
            details: Some(serde_json::json!({
                "filename": file_info.filename,
                "size": file_info.size,
                "auto_analysis": request.auto_analysis
            })),
        }).map_err(|e| e.to_string())?;

        imported_files.push(saved_file);
    }

    Ok(imported_files)
}

#[tauri::command]
async fn analyze_mcr_file(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    id: String,
) -> Result<serde_json::Value, String> {
    analyze_mcr_file_internal(&db, &id).await
}

async fn analyze_mcr_file_internal(
    db: &Arc<DatabaseManager>,
    id: &str,
) -> Result<serde_json::Value, String> {
    let file = db.get_mcr_file(id).map_err(|e| e.to_string())?;
    let file = file.ok_or("File not found")?;

    // Update status to analyzing
    db.update_mcr_file(id, UpdateMcrFileRequest {
        analysis_status: Some("analyzing".to_string()),
        validation_status: None,
        operations: None,
        estimated_runtime: None,
    }).map_err(|e| e.to_string())?;

    // Parse the MCR file
    let parsed = MCRParser::parse(&file.content, &file.filename);
    
    // Detect patterns
    let mut detected_patterns = PatternDetectionEngine::detect_patterns(&parsed);
    
    // Update file with analysis results
    db.update_mcr_file(id, UpdateMcrFileRequest {
        analysis_status: Some("completed".to_string()),
        validation_status: Some(if parsed.validation.is_valid { "passed" } else { "failed" }.to_string()),
        operations: Some(serde_json::to_value(&parsed.operations).unwrap()),
        estimated_runtime: Some(parsed.metadata.estimated_runtime),
    }).map_err(|e| e.to_string())?;

    // Save detected patterns
    let mut patterns = Vec::new();
    for mut pattern_data in detected_patterns {
        pattern_data.file_id = id.to_string();
        let pattern = db.create_pattern(pattern_data).map_err(|e| e.to_string())?;
        patterns.push(pattern);
    }

    Ok(serde_json::json!({
        "parsed": parsed,
        "patterns": patterns
    }))
}

#[tauri::command]
async fn get_patterns_by_file(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    file_id: String,
) -> Result<Vec<Pattern>, String> {
    db.get_patterns_by_file(&file_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn optimize_mcr_file(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    id: String,
    options: OptimizationOptions,
) -> Result<OptimizationResult, String> {
    let file = db.get_mcr_file(&id).map_err(|e| e.to_string())?;
    let file = file.ok_or("File not found")?;

    let result = OptimizationEngine::optimize(&file.content, &file.filename, options);

    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    db.create_system_log(CreateSystemLogRequest {
        user_id: Some(user_id),
        action: "optimize".to_string(),
        resource: "mcr_file".to_string(),
        resource_id: Some(id),
        details: Some(serde_json::json!({
            "time_saved": result.metrics.time_saved
        })),
    }).map_err(|e| e.to_string())?;

    Ok(result)
}

#[tauri::command]
async fn create_comparison(
    db: tauri::State<'_, Arc<DatabaseManager>>,
    original_file_id: String,
    modified_file_id: String,
) -> Result<serde_json::Value, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    
    let original_file = db.get_mcr_file(&original_file_id).map_err(|e| e.to_string())?;
    let modified_file = db.get_mcr_file(&modified_file_id).map_err(|e| e.to_string())?;

    let original_file = original_file.ok_or("Original file not found")?;
    let modified_file = modified_file.ok_or("Modified file not found")?;

    let comparison_result = ComparisonEngine::compare(&original_file.content, &modified_file.content);

    db.create_system_log(CreateSystemLogRequest {
        user_id: Some(user_id),
        action: "compare".to_string(),
        resource: "mcr_file".to_string(),
        resource_id: None,
        details: Some(serde_json::json!({
            "original_file": original_file.filename,
            "modified_file": modified_file.filename,
            "similarity": comparison_result["similarity"]
        })),
    }).map_err(|e| e.to_string())?;

    Ok(serde_json::json!({
        "comparison": comparison_result,
        "details": comparison_result
    }))
}

#[tauri::command]
async fn get_analytics(
    db: tauri::State<'_, Arc<DatabaseManager>>,
) -> Result<Analytics, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    db.get_analytics(&user_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_system_logs(
    db: tauri::State<'_, Arc<DatabaseManager>>,
) -> Result<Vec<SystemLog>, String> {
    let user_id = db.get_mock_user_id().map_err(|e| e.to_string())?;
    db.get_system_logs_by_user(&user_id).map_err(|e| e.to_string())
}

// Original file operations
#[tauri::command]
async fn import_mcr_files(app_handle: tauri::AppHandle) -> Result<Vec<FileInfo>, String> {
    use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
    
    let files = app_handle.dialog()
        .file()
        .add_filter("MCR Files", &["mcr", "gcode", "nc", "txt"])
        .set_title("Select MCR files to import")
        .blocking_pick_files();
    
    match files {
        Some(file_paths) => {
            let mut file_infos = Vec::new();
            
            for file_path in file_paths {
                let path_str = file_path.to_string_lossy().to_string();
                let filename = file_path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                
                match std::fs::read_to_string(&file_path) {
                    Ok(content) => {
                        let metadata = std::fs::metadata(&file_path)
                            .map_err(|e| format!("Failed to get file metadata: {}", e))?;
                        
                        if metadata.len() > 50 * 1024 * 1024 {
                            return Err(format!("File '{}' exceeds 50MB limit", filename));
                        }
                        
                        if content.contains('\0') {
                            return Err(format!("File '{}' appears to be binary, only text files are allowed", filename));
                        }
                        
                        file_infos.push(FileInfo {
                            path: path_str,
                            filename,
                            content,
                            size: metadata.len(),
                        });
                    }
                    Err(e) => return Err(format!("Failed to read file '{}': {}", filename, e)),
                }
            }
            
            Ok(file_infos)
        }
        None => Ok(Vec::new()),
    }
}

#[tauri::command]
async fn export_mcr_file(app_handle: tauri::AppHandle, filename: String, content: String) -> Result<String, String> {
    use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
    
    let base_name = filename.split('.').next().unwrap_or(&filename);
    let default_name = format!("{}_optimized.mcr", base_name);
    
    let save_path = app_handle.dialog()
        .file()
        .add_filter("MCR Files", &["mcr"])
        .set_file_name(&default_name)
        .set_title("Save optimized MCR file")
        .blocking_save_file();
    
    match save_path {
        Some(path) => {
            let path_str = path.to_string_lossy().to_string();
            match std::fs::write(&path, content) {
                Ok(_) => Ok(path_str),
                Err(e) => Err(format!("Failed to save file: {}", e)),
            }
        }
        None => Err("Save cancelled by user".to_string()),
    }
}

#[tauri::command]
async fn export_comparison_report(app_handle: tauri::AppHandle, filename: String, report_content: String) -> Result<String, String> {
    use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
    
    let base_name = filename.split('.').next().unwrap_or(&filename);
    let default_name = format!("{}_comparison_report.txt", base_name);
    
    let save_path = app_handle.dialog()
        .file()
        .add_filter("Text Files", &["txt"])
        .add_filter("All Files", &["*"])
        .set_file_name(&default_name)
        .set_title("Save comparison report")
        .blocking_save_file();
    
    match save_path {
        Some(path) => {
            let path_str = path.to_string_lossy().to_string();
            match std::fs::write(&path, report_content) {
                Ok(_) => Ok(path_str),
                Err(e) => Err(format!("Failed to save report: {}", e)),
            }
        }
        None => Err("Save cancelled by user".to_string()),
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize database
            let app_data_dir = app.path().app_data_dir().expect("failed to get app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");
            let db_path = app_data_dir.join("mcr_compare_tool.db");
            
            let db = DatabaseManager::new(db_path).expect("failed to initialize database");
            app.manage(Arc::new(db));
            
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Regular);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Original file operations
            import_mcr_files,
            export_mcr_file,
            export_comparison_report,
            // Database-backed operations
            get_projects,
            create_project,
            update_project,
            delete_project,
            get_mcr_files,
            get_mcr_file,
            import_mcr_files_native,
            analyze_mcr_file,
            get_patterns_by_file,
            optimize_mcr_file,
            create_comparison,
            get_analytics,
            get_system_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}