self.onmessage = async ({ data: { decoder, width, height, pixels } }) => {
  let texts = null;
  try {
    const { instance } = await WebAssembly.instantiate(decoder);
    const exports = instance.exports;
    const at = exports.input(pixels.length);
    new Uint8Array(exports.memory.buffer, at, pixels.length).set(pixels);
    const size = exports.decode(width, height);
    const out = exports.output();
    const framed = new Uint8Array(exports.memory.buffer, out, size);
    const view = new DataView(framed.buffer, framed.byteOffset, size);
    const read = [];
    for (let i = 0; i < size; ) {
      const length = view.getUint32(i, true);
      read.push(new TextDecoder('utf-8', { fatal: true }).decode(framed.subarray(i + 4, i + 4 + length)));
      i += 4 + length;
    }
    texts = read;
  } catch {
    texts = null;
  }
  self.postMessage(texts);
};
