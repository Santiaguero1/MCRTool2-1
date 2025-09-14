import Database from 'better-sqlite3';
import { drizzle } from 'drizzle-orm/better-sqlite3';
import * as schema from "@shared/schema.sqlite";
import path from 'path';

// For desktop app, store database in the app directory
// In Tauri, this could be configurable via path resolution
const dbPath = process.env.DATABASE_URL?.replace('file:', '') || path.join(process.cwd(), 'app.db');

console.log(`Using SQLite database at: ${dbPath}`);

const sqlite = new Database(dbPath);

// Enable foreign key constraints (important for data integrity)
sqlite.pragma('foreign_keys = ON');

export const db = drizzle(sqlite, { schema });