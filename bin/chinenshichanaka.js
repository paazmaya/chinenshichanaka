#!/usr/bin/env node

import { WASI } from "node:wasi";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { resolve, dirname, parse } from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
const wasmPath = resolve(__dirname, "..", "dist", "chinenshichanaka.wasm");

if (!existsSync(wasmPath)) {
  console.error(
    `Error: Compiled WebAssembly binary not found at ${wasmPath}.\nPlease run "npm run build" first.`,
  );
  process.exit(1);
}

const cwd = process.cwd();

// Forward arguments to WASI: resolve paths to absolute so the WASI filesystem can access them
const root = parse(cwd).root;
const preopens = {
  [root]: root,
};

// Translate filesystem-valued arguments to absolute paths for WASI. Other option
// values (for example --name or --background) must remain unchanged.
const rawArgs = process.argv.slice(2);
const translatedArgs = [];
let positionalCount = 0;
let nextIsManifestPath = false;

for (let i = 0; i < rawArgs.length; i++) {
  const arg = rawArgs[i];
  if (nextIsManifestPath) {
    translatedArgs.push(resolve(cwd, arg));
    nextIsManifestPath = false;
  } else if (arg === "--manifest") {
    translatedArgs.push(arg);
    nextIsManifestPath = true;
  } else if (arg.startsWith("--manifest=")) {
    const value = arg.slice("--manifest=".length);
    translatedArgs.push(`--manifest=${resolve(cwd, value)}`);
  } else if (arg.startsWith("-")) {
    translatedArgs.push(arg);
  } else {
    const previous = rawArgs[i - 1];
    const optionTakesValue =
      previous &&
      previous.startsWith("--") &&
      [
        "platform",
        "format",
        "name",
        "short-name",
        "colors",
        "fit",
        "padding",
        "background",
        "android-background",
        "filter",
      ].includes(previous.slice(2));
    if (optionTakesValue) {
      translatedArgs.push(arg);
    } else {
      positionalCount++;
      translatedArgs.push(resolve(cwd, arg));
    }
  }
}

if (positionalCount === 1) {
  translatedArgs.push(resolve(cwd, "icons"));
}

const wasi = new WASI({
  version: "preview1",
  args: ["chinenshichanaka", ...translatedArgs],
  env: process.env,
  preopens,
});

try {
  const wasmBuffer = await readFile(wasmPath);
  const wasmModule = await WebAssembly.compile(wasmBuffer);
  const instance = await WebAssembly.instantiate(wasmModule, wasi.getImportObject());

  const exitCode = wasi.start(instance);
  if (typeof exitCode === "number") {
    process.exit(exitCode);
  }
} catch (error) {
  if (
    error &&
    typeof error === "object" &&
    "code" in error &&
    error.code === "ERR_WASI_NOT_STARTED"
  ) {
    // WASI process exited cleanly via proc_exit
  } else if (error && typeof error.exitCode === "number") {
    process.exit(error.exitCode);
  } else {
    // Check if error is WebAssembly.RuntimeError caused by proc_exit
    // Typically in Node.js, wasi.start throws a system error or returns exit code
    console.error(error);
    process.exit(1);
  }
}
