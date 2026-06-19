use super::UseState;

pub struct Component {
    pub name: String,
    pub tag: String,
    pub inner_html: Option<String>,
    pub use_states: Vec<UseState>,
}

impl Component {
    pub fn generate(&self) -> String {
        let import = if !self.use_states.is_empty() {
            "import { useState } from 'react';\n\n".to_string()
        } else {
            String::new()
        };

        let state_lines: String = self
            .use_states
            .iter()
            .map(|s| {
                format!(
                    "const [{}, {}] = useState({});\n",
                    s.name,
                    s.setter_name(),
                    s.value
                )
            })
            .collect();

        let body = format!(
            "{state_lines}  return (\n    <{tag}>{inner}</{tag}>\n  );\n",
            tag = self.tag,
            inner = self.inner_html.as_deref().unwrap_or("")
        );

        format!(
            "{import}function {name}() {{\n{body}}}\n\nexport default {name};\n",
            name = self.name,
        )
    }

    pub fn from_yaml(yaml: &saphyr::Yaml) -> Self {
        Component {
            name: yaml["name"].as_str().unwrap_or("Component").to_string(),
            tag: yaml["type"].as_str().unwrap_or("div").to_string(),
            inner_html: yaml
                .as_mapping_get("innerHTML")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            use_states: yaml
                .as_mapping_get("useState")
                .map(UseState::from_yaml_array)
                .unwrap_or_default(),
        }
    }
}
