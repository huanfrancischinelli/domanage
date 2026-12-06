import { mount } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./app.css";
import App from "./App.svelte";
import Overlay from "./lib/Overlay.svelte";

// Both windows load the same page; the window label decides what to show.
const isOverlay = getCurrentWindow().label === "overlay";
document.documentElement.classList.toggle("overlay", isOverlay);

export default mount(isOverlay ? Overlay : App, { target: document.getElementById("app")! });
