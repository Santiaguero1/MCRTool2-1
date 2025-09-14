// Re-export the UnifiedAPI for backward compatibility and convenience
export { UnifiedAPI as default, UnifiedAPI } from './tauri-api';

// Legacy function for backward compatibility - redirects to UnifiedAPI
export async function apiRequest(
  method: string,
  url: string,
  data?: unknown | undefined,
): Promise<Response> {
  const { UnifiedAPI } = await import('./tauri-api');
  
  // For Tauri mode, throw an error suggesting migration
  try {
    // @ts-ignore - Tauri globals
    if (window.__TAURI__ || window.__TAURI_METADATA__) {
      throw new Error('Use UnifiedAPI methods in Tauri mode instead of apiRequest');
    }
  } catch {}
  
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
}
