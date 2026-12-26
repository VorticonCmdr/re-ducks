import { spawn } from "node:child_process";
import { createReadStream, existsSync } from "node:fs";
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

export default defineConfig({
  base: "./", // works in any folder of a server
  build: { target: "es2022" },
  server: { watch: { ignored: ["**/target/**", "**/pkg/**"] } },
  plugins: [rust(), gameData()],
});
