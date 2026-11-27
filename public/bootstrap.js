import init from './pkg/macro_ui.js';
const wasm = window.__MACRO_DEV__?.wasm ?? new URL('./pkg/macro_ui_bg.wasm', import.meta.url);
init({module_or_path: wasm}).catch(error => {
  console.error(error);
  document.body.textContent = `Could not start the UI: ${error.message}. Run build.ps1 and restart the app.`;
});
