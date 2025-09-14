import { invoke } from '@tauri-apps/api/core';
import { useTauri } from '../hooks/use-tauri';

// Unified API interface that works for both Tauri and web environments
export class UnifiedAPI {
  private static isTauriMode(): boolean {
    try {
      // @ts-ignore - Tauri globals
      return !!(window.__TAURI__ || window.__TAURI_METADATA__);
    } catch {
      return false;
    }
  }

  // Analytics endpoints
  static async getAnalytics(): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('get_analytics');
    } else {
      const response = await fetch('/api/analytics', { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async getTimeseriesAnalytics(range: string): Promise<any> {
    if (this.isTauriMode()) {
      // For now, return mock data since timeseries isn't implemented in Tauri backend
      return [];
    } else {
      const response = await fetch(`/api/analytics/timeseries?range=${range}`, { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  // Project endpoints
  static async getProjects(): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('get_projects');
    } else {
      const response = await fetch('/api/projects', { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async createProject(projectData: any): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('create_project', { projectData });
    } else {
      const response = await fetch('/api/projects', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(projectData),
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async updateProject(id: string, updates: any): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('update_project', { id, updates });
    } else {
      const response = await fetch(`/api/projects/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(updates),
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async deleteProject(id: string): Promise<void> {
    if (this.isTauriMode()) {
      return await invoke('delete_project', { id });
    } else {
      const response = await fetch(`/api/projects/${id}`, {
        method: 'DELETE',
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
    }
  }

  // MCR Files endpoints
  static async getMcrFiles(projectId?: string): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('get_mcr_files', { projectId });
    } else {
      const url = projectId ? `/api/mcr-files?projectId=${projectId}` : '/api/mcr-files';
      const response = await fetch(url, { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async getMcrFile(id: string): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('get_mcr_file', { id });
    } else {
      const response = await fetch(`/api/mcr-files/${id}`, { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async importMcrFilesNative(files: any[], projectId?: string, autoAnalysis: boolean = true): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('import_mcr_files_native', {
        request: {
          files,
          project_id: projectId,
          auto_analysis: autoAnalysis,
        },
      });
    } else {
      const response = await fetch('/api/mcr-files/import-native', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          files,
          projectId,
          autoAnalysis,
        }),
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async uploadMcrFiles(formData: FormData): Promise<any> {
    if (this.isTauriMode()) {
      // For Tauri mode, we should use the native file picker instead
      throw new Error('Use native file import in Tauri mode');
    } else {
      const response = await fetch('/api/mcr-files/upload', {
        method: 'POST',
        body: formData,
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  // Analysis endpoints
  static async analyzeMcrFile(id: string): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('analyze_mcr_file', { id });
    } else {
      const response = await fetch(`/api/mcr-files/${id}/analyze`, {
        method: 'POST',
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async getPatternsByFile(fileId: string): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('get_patterns_by_file', { fileId });
    } else {
      const response = await fetch(`/api/mcr-files/${fileId}/patterns`, { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async updatePattern(id: string, updates: any): Promise<any> {
    if (this.isTauriMode()) {
      // Pattern updates not implemented in Tauri backend yet
      return Promise.resolve({});
    } else {
      const response = await fetch(`/api/patterns/${id}`, {
        method: 'PATCH',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(updates),
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  // Optimization endpoints
  static async optimizeMcrFile(id: string, options: any): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('optimize_mcr_file', { id, options });
    } else {
      const response = await fetch(`/api/mcr-files/${id}/optimize`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(options),
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  // Comparison endpoints
  static async createComparison(originalFileId: string, modifiedFileId: string): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('create_comparison', { originalFileId, modifiedFileId });
    } else {
      const response = await fetch('/api/comparisons', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ originalFileId, modifiedFileId }),
        credentials: 'include',
      });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  static async getComparisons(): Promise<any> {
    if (this.isTauriMode()) {
      // Comparisons history not implemented in Tauri backend yet
      return [];
    } else {
      const response = await fetch('/api/comparisons', { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  // System logs endpoints
  static async getSystemLogs(): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('get_system_logs');
    } else {
      const response = await fetch('/api/system-logs', { credentials: 'include' });
      if (!response.ok) throw new Error(`${response.status}: ${response.statusText}`);
      return response.json();
    }
  }

  // File operations (Tauri-specific)
  static async importFilesNative(): Promise<any> {
    if (this.isTauriMode()) {
      return await invoke('import_mcr_files');
    } else {
      throw new Error('Native file import only available in desktop mode');
    }
  }

  static async exportMcrFile(filename: string, content: string): Promise<string> {
    if (this.isTauriMode()) {
      return await invoke('export_mcr_file', { filename, content });
    } else {
      throw new Error('Native file export only available in desktop mode');
    }
  }

  static async exportComparisonReport(filename: string, reportContent: string): Promise<string> {
    if (this.isTauriMode()) {
      return await invoke('export_comparison_report', { filename, reportContent });
    } else {
      throw new Error('Native file export only available in desktop mode');
    }
  }
}

// Backward compatibility: Export functions that match the original API
export const apiRequest = async (method: string, url: string, data?: unknown): Promise<Response> => {
  if (UnifiedAPI.isTauriMode()) {
    throw new Error('Use UnifiedAPI in Tauri mode instead of apiRequest');
  }
  
  const res = await fetch(url, {
    method,
    headers: data ? { "Content-Type": "application/json" } : {},
    body: data ? JSON.stringify(data) : undefined,
    credentials: "include",
  });

  if (!res.ok) {
    const text = (await res.text()) || res.statusText;
    throw new Error(`${res.status}: ${text}`);
  }
  
  return res;
};

export default UnifiedAPI;