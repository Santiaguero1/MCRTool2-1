import { relations } from "drizzle-orm";
import { sqliteTable, text, integer, real, blob } from "drizzle-orm/sqlite-core";
import { createInsertSchema } from "drizzle-zod";
import { z } from "zod";

export const users = sqliteTable("users", {
  id: text("id").primaryKey(),
  username: text("username").notNull().unique(),
  email: text("email").notNull().unique(),
  password: text("password").notNull(),
  createdAt: integer("created_at", { mode: "timestamp" }).notNull(),
});

export const projects = sqliteTable("projects", {
  id: text("id").primaryKey(),
  name: text("name").notNull(),
  description: text("description"),
  status: text("status").notNull().default("active"), // active, completed, on_hold
  userId: text("user_id").notNull().references(() => users.id, { onDelete: "cascade" }),
  createdAt: integer("created_at", { mode: "timestamp" }).notNull(),
  updatedAt: integer("updated_at", { mode: "timestamp" }).notNull(),
});

export const mcrFiles = sqliteTable("mcr_files", {
  id: text("id").primaryKey(),
  filename: text("filename").notNull(),
  originalName: text("original_name").notNull(),
  content: text("content").notNull(),
  size: integer("size").notNull(),
  format: text("format").notNull(), // mcr, gcode, nc
  version: text("version"),
  projectId: text("project_id").references(() => projects.id, { onDelete: "cascade" }),
  userId: text("user_id").notNull().references(() => users.id, { onDelete: "cascade" }),
  analysisStatus: text("analysis_status").notNull().default("pending"), // pending, analyzing, completed, failed
  validationStatus: text("validation_status").notNull().default("pending"), // pending, passed, failed
  operations: text("operations", { mode: "json" }).$type<any>(), // parsed operations data
  estimatedRuntime: integer("estimated_runtime"), // in minutes
  createdAt: integer("created_at", { mode: "timestamp" }).notNull(),
  updatedAt: integer("updated_at", { mode: "timestamp" }).notNull(),
});

export const patterns = sqliteTable("patterns", {
  id: text("id").primaryKey(),
  fileId: text("file_id").notNull().references(() => mcrFiles.id, { onDelete: "cascade" }),
  type: text("type").notNull(), // tool_change, path_optimization, speed_feed, etc
  description: text("description").notNull(),
  impact: text("impact").notNull(), // high, medium, low
  confidence: real("confidence").notNull(), // 0-100
  suggestion: text("suggestion").notNull(),
  estimatedTimeSaving: integer("estimated_time_saving"), // in minutes
  applied: integer("applied", { mode: "boolean" }).notNull().default(false),
  metadata: text("metadata", { mode: "json" }).$type<any>(), // additional pattern-specific data
  createdAt: integer("created_at", { mode: "timestamp" }).notNull(),
});

export const comparisons = sqliteTable("comparisons", {
  id: text("id").primaryKey(),
  originalFileId: text("original_file_id").notNull().references(() => mcrFiles.id, { onDelete: "cascade" }),
  modifiedFileId: text("modified_file_id").notNull().references(() => mcrFiles.id, { onDelete: "cascade" }),
  userId: text("user_id").notNull().references(() => users.id, { onDelete: "cascade" }),
  addedLines: integer("added_lines").notNull().default(0),
  removedLines: integer("removed_lines").notNull().default(0),
  modifiedLines: integer("modified_lines").notNull().default(0),
  similarity: real("similarity").notNull(), // 0-100
  differences: text("differences", { mode: "json" }).$type<any>(), // detailed diff data
  summary: text("summary"),
  createdAt: integer("created_at", { mode: "timestamp" }).notNull(),
});

export const systemLogs = sqliteTable("system_logs", {
  id: text("id").primaryKey(),
  userId: text("user_id").references(() => users.id, { onDelete: "cascade" }),
  action: text("action").notNull(),
  resource: text("resource").notNull(),
  resourceId: text("resource_id"),
  details: text("details", { mode: "json" }).$type<any>(),
  createdAt: integer("created_at", { mode: "timestamp" }).notNull(),
});

// Relations (same as PostgreSQL version)
export const usersRelations = relations(users, ({ many }) => ({
  projects: many(projects),
  mcrFiles: many(mcrFiles),
  comparisons: many(comparisons),
  systemLogs: many(systemLogs),
}));

export const projectsRelations = relations(projects, ({ one, many }) => ({
  user: one(users, {
    fields: [projects.userId],
    references: [users.id],
  }),
  mcrFiles: many(mcrFiles),
}));

export const mcrFilesRelations = relations(mcrFiles, ({ one, many }) => ({
  user: one(users, {
    fields: [mcrFiles.userId],
    references: [users.id],
  }),
  project: one(projects, {
    fields: [mcrFiles.projectId],
    references: [projects.id],
  }),
  patterns: many(patterns),
  originalComparisons: many(comparisons, {
    relationName: "originalFile",
  }),
  modifiedComparisons: many(comparisons, {
    relationName: "modifiedFile",
  }),
}));

export const patternsRelations = relations(patterns, ({ one }) => ({
  file: one(mcrFiles, {
    fields: [patterns.fileId],
    references: [mcrFiles.id],
  }),
}));

export const comparisonsRelations = relations(comparisons, ({ one }) => ({
  user: one(users, {
    fields: [comparisons.userId],
    references: [users.id],
  }),
  originalFile: one(mcrFiles, {
    fields: [comparisons.originalFileId],
    references: [mcrFiles.id],
    relationName: "originalFile",
  }),
  modifiedFile: one(mcrFiles, {
    fields: [comparisons.modifiedFileId],
    references: [mcrFiles.id],
    relationName: "modifiedFile",
  }),
}));

export const systemLogsRelations = relations(systemLogs, ({ one }) => ({
  user: one(users, {
    fields: [systemLogs.userId],
    references: [users.id],
  }),
}));

// Insert schemas
export const insertUserSchema = createInsertSchema(users).omit({
  createdAt: true,
});

export const insertProjectSchema = createInsertSchema(projects).omit({
  createdAt: true,
  updatedAt: true,
});

export const insertMcrFileSchema = createInsertSchema(mcrFiles).omit({
  createdAt: true,
  updatedAt: true,
});

export const insertPatternSchema = createInsertSchema(patterns).omit({
  createdAt: true,
});

export const insertComparisonSchema = createInsertSchema(comparisons).omit({
  createdAt: true,
});

export const insertSystemLogSchema = createInsertSchema(systemLogs).omit({
  createdAt: true,
});

// Types
export type User = typeof users.$inferSelect;
export type InsertUser = z.infer<typeof insertUserSchema>;

export type Project = typeof projects.$inferSelect;
export type InsertProject = z.infer<typeof insertProjectSchema>;

export type McrFile = typeof mcrFiles.$inferSelect;
export type InsertMcrFile = z.infer<typeof insertMcrFileSchema>;

export type Pattern = typeof patterns.$inferSelect;
export type InsertPattern = z.infer<typeof insertPatternSchema>;

export type Comparison = typeof comparisons.$inferSelect;
export type InsertComparison = z.infer<typeof insertComparisonSchema>;

export type SystemLog = typeof systemLogs.$inferSelect;
export type InsertSystemLog = z.infer<typeof insertSystemLogSchema>;