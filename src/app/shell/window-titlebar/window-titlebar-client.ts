import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

function currentWindow() {
  return isTauri() ? getCurrentWindow() : undefined;
}

export async function closeCurrentWindow() {
  await currentWindow()?.close();
}

export async function minimizeCurrentWindow() {
  await currentWindow()?.minimize();
}

export async function toggleCurrentWindowMaximize() {
  await currentWindow()?.toggleMaximize();
}

export async function startCurrentWindowDragging() {
  await currentWindow()?.startDragging();
}
