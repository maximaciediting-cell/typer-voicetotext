import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow, type Window } from "@tauri-apps/api/window";
import App from "./App";
import Overlay from "./Overlay";

(async () => {
  const win: Window = getCurrentWindow();
  const Root = win.label === "overlay" ? Overlay : App;
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <Root />
    </React.StrictMode>
  );
})();
