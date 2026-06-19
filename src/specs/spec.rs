use super::Component;

#[cfg(test)]
mod tests {
    use super::*;
    use saphyr::{LoadableYamlNode, Yaml};

    #[test]
    fn test_simple_component() {
        let yaml_str = r#"
filePath: "/Users/ms/Work/akars/apps/react/App.tsx"
component:
  name: "App"
  type: "div"
  innerHTML: "Hello World!"
"#;
        let docs = Yaml::load_from_str(yaml_str).unwrap();
        let spec = Spec::from_yaml(&docs[0]);
        let output = spec.component.generate();
        let expected = "function App() {\n  return (\n    <div>Hello World!</div>\n  );\n}\n\nexport default App;\n";
        assert_eq!(output, expected);
    }
}

pub struct Spec {
    pub file_path: String,
    pub component: Component,
}

impl Spec {
    pub fn from_yaml(doc: &saphyr::Yaml) -> Self {
        Spec {
            file_path: doc["filePath"]
                .as_str()
                .unwrap_or_else(|| {
                    eprintln!("Missing 'filePath' in YAML");
                    std::process::exit(1);
                })
                .to_string(),
            component: Component::from_yaml(&doc["component"]),
        }
    }
}
