import { api, required } from "../api/client";
import { useRemote } from "../copy/use-remote";

const loadProjects = () => required(api.GET("/admin/projects"));

export function useSharedProjects() {
  return useRemote(loadProjects);
}
