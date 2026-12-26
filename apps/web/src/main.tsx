import "./styles.css";
import "./theme";

import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { router } from "./router";

const container = document.getElementById("root");
if (container === null) throw new Error("index.html has no #root");

if (import.meta.env.PROD) void navigator.serviceWorker.register("/service-worker.js");

createRoot(container).render(
  <StrictMode>
    <RouterProvider router={router} />
  </StrictMode>,
);
