use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct LanguageOptions {
  pub language: String,
  pub env: Option<Vec<String>>,
  pub shell: Option<Vec<String>>,
  pub versions: Option<Vec<String>>,
  pub packages: Option<Vec<String>>,
}

pub fn get_language(language: &str) -> LanguageOptions {
  let content = match language {
    "Python" => include_str!("../templates/languages/python.json"),
    "C++" => include_str!("../templates/languages/cpp.json"),
    "C#" => include_str!("../templates/languages/csharp.json"),
    "JavaScript" => include_str!("../templates/languages/javascript.json"),
    "Rust" => include_str!("../templates/languages/rust.json"),
    _ => panic!("Unknown language: {}", language),
  };

  let o: LanguageOptions = serde_json::from_str(content).expect("Deserialization failed");
  return o;
}
