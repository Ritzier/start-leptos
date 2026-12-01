// ====== Websocket =====
let websocket = variable::get("websocket");
if websocket == false {
    file::delete("websocket_trait");
    file::delete("app/src/pages/home/ws");
}

// ===== Style =====
let style = variable::get("style");

if style == "default" {
    file::delete("style/tailwind.scss");
}

// Add to global variable
// variable::set("style", style);
// Cleanup
file::delete("styles");

// ===== TypeScript =====
let ts = variable::get("typescript");

if ts == false {
    file::delete("tsconfig.json");
    file::delete("ts");
    file::delete("app/build.rs");
}

// ===== Docker =====
let docker = variable::get("docker");
// Move these file out
if docker == true {
    file::rename("Docker/Dockerfile", "Dockerfile");
    file::rename("Docker/docker-compose.yml", "docker-compose.yml");
}
// Cleanup
file::delete("Docker");

// ====== Cucumber =====
let cucumber = variable::get("cucumber");

if (cucumber == false) {
    file::delete("e2e-tests");
}

// ====== Benchmark =====
let benchmark = variable::get("benchmark");
if benchmark == "" {
    variable::set("benchmark", false);
    benchmark = false;
}
if (benchmark == false) {
    file::delete("benchmark");
}
