import { mount } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./app.css";
import App from "./App.svelte";
import Overlay from "./lib/Overlay.svelte";

// As duas janelas carregam a mesma página; o rótulo decide o que mostrar.
const isOverlay = getCurrentWindow().label === "overlay";
document.documentElement.classList.toggle("overlay", isOverlay);

export default mount(isOverlay ? Overlay : App, { target: document.getElementById("app")! });
