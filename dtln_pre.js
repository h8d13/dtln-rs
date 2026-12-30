Module.noInitialRun = true;

// TFLite writes all of its logging to stderr, which emscripten sends to
// console.error. Route its informational lines to console.info so that only
// real problems show up as errors. A printErr supplied by the embedder wins.
Module.printErr ??= (...args) => {
  const isInfo = /^(INFO|VERBOSE): /.test(String(args[0]));
  (isInfo ? console.info : console.error)(...args);
};

function getRandomValues(abv) {
  let len = abv.length;
  while (len--) {
    abv[len] = Math.random() * Number.MAX_SAFE_INTEGER;
  }
  return abv;
}

// AudioWorklets are pain and horror. Many common facilities aren't implemented
// in them by default. As an example, the crypto and performance APIs are not
// available. These are used by emscripten as the base of some of its POSIX
// emulation layer, and so we have to provide them. It's *very* important that
// the getRandomValues polyfill isn't used anywhere else, because it is using
// Math.random(), and will not produce a secure seed.
let crypto = typeof AudioWorkletGlobalScope !== 'undefined'?{getRandomValues}:window.crypto;
let performance = typeof AudioWorkletGlobalScope !== 'undefined'?{now:()=>Date.now()}:window.performance;
