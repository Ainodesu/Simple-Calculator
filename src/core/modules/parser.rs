use std::fs;
use toml;

pub fn parse_toml(file: &str, header: &str, subheader: &str) -> String
{
    let content = fs::read_to_string(file)
        .expect("Failed to read config!");

    let config: toml::Value = toml::from_str(&content)
        .expect("Invalid TOML!");

    let version = config[header][subheader]
        .as_str()
        .expect("Name not found")
        .to_string();

    version
}