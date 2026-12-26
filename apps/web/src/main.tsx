import "./styles.css";

import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { router } from "./router";
import { restoreSession } from "./session";

const container = document.getElementById("root");
if (container === null) throw new Error("index.html has no #root");

await restoreSession();
createRoot(container).render(
  <StrictMode>
    <RouterProvider router={router} />
  </StrictMode>,
);
