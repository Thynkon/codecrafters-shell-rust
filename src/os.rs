use std::{env, path::Path};

pub fn exist_in_path(cmd: &str) -> Option<String> {
    let path_env = env::var("PATH").unwrap();
    let path_dirs = path_env.split(":");

    for path in path_dirs {
        let p = Path::new(path).join(cmd);
        if p.exists() {
            return Some(path.to_string());
        }
    }

    None
}

pub fn directory_exists(path: &str) -> bool {
    let p = Path::new(path);
    p.exists()
}

pub fn current_dir() -> String {
    env::current_dir().unwrap().display().to_string()
}
