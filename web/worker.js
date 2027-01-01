const wasm = fetch('elengine.wasm')
  .then(r => { if (!r.ok) throw Error(r.status); return r.arrayBuffer(); })
  .then(b => WebAssembly.instantiate(b))
  .then(m => m.instance.exports);
wasm.then(() => postMessage('ready'), e => setTimeout(() => { throw e; }));
onmessage = async ({ data: [fn, args] }) => postMessage((await wasm)[fn](...args) ?? 0);
