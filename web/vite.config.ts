import { execFileSync, spawn } from "node:child_process";
import { createReadStream, existsSync, mkdirSync, readFileSync } from "node:fs";
import { hostname, networkInterfaces } from "node:os";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vite";

/** Builds the module again when a Rust file changes, one build at a time, and reloads the page. */
function rust(): Plugin {
  return {
    name: "rust",
    apply: "serve",
    configureServer(server) {
      let running = false;
      let again = false;
      const build = (): void => {
        if (running) {
          again = true;
          return;
        }
        running = true;
        spawn("npm", ["run", "wasm"], { stdio: "inherit" }).on("close", (code) => {
          running = false;
          if (again) {
            again = false;
            build();
          } else if (code === 0) server.ws.send({ type: "full-reload" });
        });
      };
      server.watcher.on("change", (file) => {
        if (/\/crates\/.*\.(rs|toml)$/.test(file)) build();
      });
    },
  };
}

/** The game's data file is not in the repository and never in the published page. */
function gameData(): Plugin {
  const path = fileURLToPath(new URL("../game/Eggs/Main.egg", import.meta.url));
  return {
    name: "game-data",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/Main.egg", (_, answer) => {
        if (existsSync(path)) createReadStream(path).pipe(answer);
        else answer.writeHead(404).end();
      });
    },
  };
}

/**
 * For `npm run lan`: other devices get sound only over HTTPS, so this makes a certificate for this computer.
 * No browser knows it, hence the warning at the first visit. Key and certificate stay in build/, outside the repository.
 */
function certificate(): { key: Buffer; cert: Buffer } {
  const folder = fileURLToPath(new URL("../build/lan/", import.meta.url));
  const [key, cert] = [`${folder}key.pem`, `${folder}cert.pem`];
  if (!existsSync(key) || !existsSync(cert)) {
    mkdirSync(folder, { recursive: true });
    const addresses = Object.values(networkInterfaces()).flatMap((list) => list ?? []);
    const names = ["DNS:localhost", `DNS:${hostname()}`, ...addresses.filter((a) => a.family === "IPv4").map((a) => `IP:${a.address}`)];
    execFileSync("openssl", [
      ..."req -x509 -newkey rsa:2048 -nodes -days 365 -subj /CN=ducks".split(" "),
      ...["-addext", `subjectAltName=${names.join(",")}`, "-addext", "extendedKeyUsage=serverAuth"],
      ...["-keyout", key, "-out", cert],
    ], { stdio: "pipe" });
  }
  return { key: readFileSync(key), cert: readFileSync(cert) };
}

export default defineConfig(({ mode }) => ({
  base: "./", // works in any folder of a server
  build: { target: "es2022" },
  server: {
    watch: { ignored: ["**/target/**", "**/pkg/**"] },
    // No reloads there: they would end somebody's game
    ...(mode === "lan" && { host: true, port: 5443, strictPort: true, hmr: false, https: certificate() }),
  },
  plugins: [rust(), gameData()],
}));
