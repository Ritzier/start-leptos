// Initialize
for file in file::listdir("leptos-workspace") {
    let parts = file.split("/");
    let len = parts.len();

    let path = parts[len - 2] + "/" + parts[len - 1];
    let filename = parts[len - 1];

    file::rename(file, filename);
}

// Cleanup
file::delete("leptos-workspace");
