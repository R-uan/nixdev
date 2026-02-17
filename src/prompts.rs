use inquire::{
  MultiSelect, Select, formatter::MultiOptionFormatter, list_option::ListOption,
  validator::Validation,
};

pub fn language_prompt() -> Result<Vec<String>, Box<dyn std::error::Error>> {
  let supported_languages: Vec<String> = vec![
    "C++".to_string(),
    "C#".to_string(),
    "Rust".to_string(),
    "JavaScript".to_string(),
    "Python".to_string(),
  ];

  let lang_formatter: MultiOptionFormatter<'_, String> =
    &|a| format!("- {} languages selected (ᵔ ᵕ ᵔ)", a.len());

  let lang_validator = |a: &[ListOption<&String>]| {
    if a.is_empty() {
      return Ok(Validation::Invalid(
        "SELECT AT LEAST ONE MODEL ( ｡ •̀ ᴖ •́ ｡)".into(),
      ));
    }
    return Ok(Validation::Valid);
  };

  return Ok(
    MultiSelect::new("Select at least one language", supported_languages)
      .with_formatter(lang_formatter)
      .with_validator(lang_validator)
      .prompt()?,
  );
}

pub fn packages_prompt(packages: Vec<String>) -> Result<Vec<String>, Box<dyn std::error::Error>> {
  let package_formatter: MultiOptionFormatter<'_, String> =
    &|a| format!("- {} packages selected", a.len());

  let package_validator = |_a: &[ListOption<&String>]| {
    return Ok(Validation::Valid);
  };

  return Ok(
    MultiSelect::new("Select desired packages", packages)
      .with_formatter(package_formatter)
      .with_validator(package_validator)
      .prompt()?,
  );
}

pub fn versions_prompt(
  language: &str,
  versions: Vec<String>,
) -> Result<String, Box<dyn std::error::Error>> {
  let message = format!("Select a {language} version");
  return Ok(Select::new(&message, versions.clone()).prompt()?);
}
