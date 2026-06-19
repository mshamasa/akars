pub enum StateType {
    Primitive,
    Object,
    Array,
    Unknown,
}

impl StateType {
    fn from_str(s: &str) -> Self {
        match s {
            "primitive" => StateType::Primitive,
            "object" => StateType::Object,
            "array" => StateType::Array,
            _ => StateType::Unknown,
        }
    }
}

pub struct UseState {
    pub name: String,
    pub value: String,
}

impl UseState {
    pub fn from_yaml_array(yaml: &saphyr::Yaml) -> Vec<Self> {
        let Some(seq) = yaml.as_sequence() else {
            return vec![];
        };
        seq.iter()
            .filter_map(|item| {
                item.as_mapping()?
                    .iter()
                    .next()
                    .map(|(k, v)| UseState::parse(k.as_str().unwrap_or(""), v))
            })
            .collect()
    }

    fn parse(name: &str, yaml: &saphyr::Yaml) -> Self {
        let state_type = StateType::from_str(yaml["type"].as_str().unwrap_or("primitive"));
        let value = match state_type {
            StateType::Object => Self::format_object_value(&yaml["value"]),
            StateType::Array => Self::format_array_value(&yaml["value"]),
            StateType::Primitive | StateType::Unknown => {
                Self::format_primitive_value(&yaml["value"])
            }
        };
        UseState {
            name: name.to_string(),
            value,
        }
    }

    fn format_array_value(yaml: &saphyr::Yaml) -> String {
        let Some(seq) = yaml.as_sequence() else {
            return "[]".to_string();
        };
        let items: Vec<String> = seq
            .iter()
            .map(|v| Self::format_primitive_value(v))
            .collect();
        format!("[{}]", items.join(", "))
    }

    fn format_object_value(yaml: &saphyr::Yaml) -> String {
        let Some(map) = yaml.as_mapping() else {
            return "{}".to_string();
        };
        let fields: Vec<String> = map
            .iter()
            .filter_map(|(k, v)| {
                k.as_str()
                    .map(|key| format!("{}: {}", key, Self::format_primitive_value(v)))
            })
            .collect();
        format!("{{{}}}", fields.join(", "))
    }

    fn format_primitive_value(yaml: &saphyr::Yaml) -> String {
        if let Some(n) = yaml.as_integer() {
            n.to_string()
        } else if let Some(f) = yaml.as_floating_point() {
            f.to_string()
        } else if let Some(b) = yaml.as_bool() {
            b.to_string()
        } else if let Some(s) = yaml.as_str() {
            format!("\"{}\"", s)
        } else {
            "undefined".to_string()
        }
    }

    pub fn setter_name(&self) -> String {
        let mut chars = self.name.chars();
        match chars.next() {
            None => String::from("set"),
            Some(c) => format!("set{}{}", c.to_uppercase(), chars.as_str()),
        }
    }
}
