import { useQuery } from "@tanstack/react-query";
import { UnifiedAPI } from "@/lib/api";
import type { Project } from "@shared/schema";

export function useProjects() {
  return useQuery<Project[]>({
    queryKey: ["projects"],
    queryFn: () => UnifiedAPI.getProjects(),
  });
}
