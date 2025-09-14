import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

// Check if we're running in Tauri desktop app
export function useTauri() {
  const [isTauri, setIsTauri] = useState(false);
  
  useEffect(() => {
    // Check if Tauri API is available
    const checkTauri = async () => {
      try {
        // @ts-ignore - Tauri globals
        if (window.__TAURI__ || window.__TAURI_METADATA__) {
          setIsTauri(true);
        }
      } catch {
        setIsTauri(false);
      }
    };
    
    checkTauri();
  }, []);
  
  return isTauri;
}

// Tauri command types
export interface TauriFileInfo {
  path: string;
  filename: string;
  content: string;
  size: number;
}

// Native file operations using Tauri
export function useTauriFileOperations() {
  const isTauri = useTauri();
  
  const importFiles = async (): Promise<TauriFileInfo[]> => {
    if (!isTauri) {
      throw new Error('Tauri file operations are only available in desktop mode');
    }
    
    try {
      const files = await invoke<TauriFileInfo[]>('import_mcr_files');
      return files || [];
    } catch (error) {
      console.error('Failed to import files:', error);
      throw error;
    }
  };
  
  const exportFile = async (filename: string, content: string): Promise<string> => {
    if (!isTauri) {
      throw new Error('Tauri file operations are only available in desktop mode');
    }
    
    try {
      const savedPath = await invoke<string>('export_mcr_file', {
        filename,
        content,
      });
      return savedPath;
    } catch (error) {
      console.error('Failed to export file:', error);
      throw error;
    }
  };
  
  const exportReport = async (filename: string, reportContent: string): Promise<string> => {
    if (!isTauri) {
      throw new Error('Tauri file operations are only available in desktop mode');
    }
    
    try {
      const savedPath = await invoke<string>('export_comparison_report', {
        filename,
        reportContent,
      });
      return savedPath;
    } catch (error) {
      console.error('Failed to export report:', error);
      throw error;
    }
  };
  
  return {
    isTauri,
    importFiles,
    exportFile,
    exportReport,
  };
}