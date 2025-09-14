import { randomUUID } from 'crypto';

/**
 * Generate a UUID for use in SQLite database inserts
 * This replaces the PostgreSQL gen_random_uuid() function
 */
export function generateId(): string {
  return randomUUID();
}

/**
 * Get current timestamp for SQLite database operations
 * This replaces PostgreSQL's defaultNow() functionality
 */
export function getCurrentTimestamp(): Date {
  return new Date();
}

/**
 * Prepare insert data with generated ID and timestamps for SQLite
 */
export function prepareInsert<T extends Record<string, any>>(data: Omit<T, 'id' | 'createdAt'>): T & { id: string; createdAt: Date } {
  return {
    ...data,
    id: generateId(),
    createdAt: getCurrentTimestamp(),
  } as T & { id: string; createdAt: Date };
}

/**
 * Prepare update data with updated timestamp for SQLite
 */
export function prepareUpdate<T extends Record<string, any>>(data: T): T & { updatedAt: Date } {
  return {
    ...data,
    updatedAt: getCurrentTimestamp(),
  };
}