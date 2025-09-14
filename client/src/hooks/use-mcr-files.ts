import { useQuery } from "@tanstack/react-query";
import { UnifiedAPI } from "@/lib/api";
import type { McrFile } from "@shared/schema";

export function useMcrFiles(projectId?: string) {
  return useQuery<McrFile[]>({
    queryKey: projectId ? ["mcr-files", { projectId }] : ["mcr-files"],
    queryFn: () => UnifiedAPI.getMcrFiles(projectId),
  });
}

export function useMcrFile(id: string) {
  return useQuery<McrFile>({
    queryKey: ["mcr-files", id],
    queryFn: () => UnifiedAPI.getMcrFile(id),
    enabled: !!id,
  });
}
