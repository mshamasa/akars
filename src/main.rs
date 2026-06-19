mod specs;

use saphyr::{LoadableYamlNode, Yaml};
use specs::Spec;
use std::{collections::HashMap, env, fs, path::Path};


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: akars <file.yaml>");
        std::process::exit(1);
    }

    let content = fs::read_to_string(&args[1]).unwrap_or_else(|e| {
        eprintln!("Error reading file '{}': {}", &args[1], e);
        std::process::exit(1);
    });

    let docs = Yaml::load_from_str(&content).unwrap_or_else(|e| {
        eprintln!("Error parsing YAML: {}", e);
        std::process::exit(1);
    });

    let mut seen: HashMap<String, u32> = HashMap::new();

    for doc in docs {
        let spec = Spec::from_yaml(&doc);
        let output = spec.component.generate();

        let count = seen.entry(spec.file_path.clone()).or_insert(0);
        *count += 1;
        let file_path = if *count > 1 {
            let path = Path::new(&spec.file_path);
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .map(|e| format!(".{}", e))
                .unwrap_or_default();
            let parent = path
                .parent()
                .map(|p| p.to_string_lossy().to_string() + "/")
                .unwrap_or_default();
            format!("{}{}{}{}", parent, stem, count, ext)
        } else {
            spec.file_path.clone()
        };

        if let Some(parent) = Path::new(&file_path).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).unwrap_or_else(|e| {
                    eprintln!("Error creating directories for '{}': {}", &file_path, e);
                    std::process::exit(1);
                });
            }
        }

        fs::write(&file_path, &output).unwrap_or_else(|e| {
            eprintln!("Error writing to '{}': {}", &file_path, e);
            std::process::exit(1);
        });

        println!("Written to {}", file_path);
    }
}
