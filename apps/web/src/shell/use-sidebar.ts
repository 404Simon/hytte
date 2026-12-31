import { useLocation, useNavigate, useRouter } from "@tanstack/react-router";

import { PHONE, useMedia } from "../ui/use-media";

declare module "@tanstack/react-router" {
  interface HistoryState {
    sidebarOpen?: true;
  }
}

export function useSidebar() {
  const phone = useMedia(PHONE);
  const requested = useLocation({ select: ({ state }) => state.sidebarOpen === true });
  const navigate = useNavigate();
  const { history } = useRouter();
  return {
    open: requested && phone,
    show: () => navigate({ to: ".", search: true, state: { sidebarOpen: true } }),
    close: () => history.back(),
  };
}
