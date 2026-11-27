// Loaded only by the development shell. Application behavior stays in Rust/WASM.
window.__MACRO_DEV__ = {wasm: '/pkg/macro_ui.wasm'};
(() => {
  let previous;
  let queue = Promise.resolve();
  let reloading = false;
  let stopped = false;
  let socket;
  window.addEventListener('macro-rust-shutdown', () => {
    stopped = true;
    socket?.close();
    document.documentElement.dataset.devReload = 'stopped';
  });
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

  async function status() {
    for (let attempt = 0; attempt < 80; attempt++) {
      if (stopped) throw new Error('Development service stopped.');
      try {
        const response = await fetch('/__dev/status', {cache: 'no-store'});
        if (response.ok) return await response.json();
      } catch (_) { /* Wait for the native service during a backend rebuild. */ }
      await sleep(100);
    }
    throw new Error('Development service did not restart; check target/development.log.');
  }

  async function styles() {
    const links = [...document.querySelectorAll('link[rel="stylesheet"]')];
    await Promise.all(links.map(old => new Promise((resolve, reject) => {
      const next = old.cloneNode();
      const url = new URL(old.href);
      url.searchParams.set('live', Date.now().toString());
      next.href = url.href;
      next.onload = () => { old.remove(); resolve(); };
      next.onerror = () => { next.remove(); reject(new Error('Stylesheet reload failed')); };
      old.after(next);
    })));
  }

  async function refresh() {
    if (reloading || stopped) return;
    const next = await status();
    const cssOnly = previous && next.server_pid === previous.server_pid &&
      next.wasm === previous.wasm && next.assets === previous.assets;
    if (cssOnly) {
      if (next.styles !== previous.styles) {
        const start = performance.now();
        await styles();
        document.documentElement.dataset.devLastUpdate = 'css';
        console.info(`[dev] CSS updated in ${(performance.now() - start).toFixed(0)} ms; state preserved.`);
      }
      previous = next;
    } else {
      reloading = true;
      window.location.reload();
    }
  }

  function connect() {
    if (stopped) return;
    socket = new WebSocket('ws://127.0.0.1:3402/live_reload');
    socket.onopen = () => {
      document.documentElement.dataset.devReload = 'connected';
      // Reconcile builds missed while this tab or the watcher was disconnected.
      queue = queue.then(refresh).catch(console.error);
    };
    socket.onmessage = event => {
      const message = JSON.parse(event.data);
      if (message.all || message.css) queue = queue.then(refresh).catch(console.error);
    };
    socket.onclose = () => {
      document.documentElement.dataset.devReload = stopped ? 'stopped' : 'reconnecting';
      if (!reloading && !stopped) setTimeout(connect, 200);
    };
    socket.onerror = () => socket.close();
  }

  status().then(initial => { previous = initial; connect(); }).catch(console.error);
})();

