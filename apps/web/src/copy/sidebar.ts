import { api } from "../api/client";
import { type Sidebar, useCopy } from "./copy";
import { change } from "./sync";

export async function arrangeSidebar(changes: Partial<Sidebar>) {
  const before = useCopy.getState().sidebar;
  const sidebar = { ...before, ...changes };
  useCopy.setState({ sidebar });
  try {
    await change(api.PUT("/sidebar", { body: sidebar }));
  } catch (error) {
    useCopy.setState({ sidebar: before });
    throw error;
  }
}
