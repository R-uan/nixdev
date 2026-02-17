#![allow(clippy::needless_return)]

use std::fs;

use inquire::Text;
use tera::{Context, Tera};

use crate::{
  languages::{LanguageOptions, get_language},
  prompts::{language_prompt, packages_prompt, versions_prompt},
};
pub mod languages;
pub mod prompts;
pub mod template;

pub struct FlakeOptions {
  pub description: String,
  pub packages: Vec<String>,
  pub commands: Vec<String>,
  pub enviroment: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let description = Text::new("Flake description: ").prompt()?;

  let languages: Vec<String> = language_prompt()?;
  let language_options: Vec<LanguageOptions> = languages.iter().map(|l| get_language(l)).collect();

  let mut shell_commands: Vec<String> = vec![];
  let mut selected_packages: Vec<String> = vec![];
  let mut selected_versions: Vec<String> = vec![];
  let mut enviroment_variables: Vec<String> = vec![];

  for language in &language_options {
    if let Some(versions) = &language.versions {
      let version = versions_prompt(&language.language, versions.clone())?;
      selected_versions.push(version);
    }

    if let Some(packages) = &language.packages {
      let selected = packages_prompt(packages.clone())?;
      selected_packages.extend(selected);
    }

    if let Some(env) = &language.env {
      enviroment_variables.extend(env.clone());
    }

    if let Some(commands) = &language.shell {
      shell_commands.extend(commands.clone());
    }
  }

  let options = FlakeOptions {
    commands: shell_commands,
    description,
    packages: selected_packages,
    enviroment: enviroment_variables,
  };

  let flake = use_template(&options)?;
  write_file(&flake);
  Ok(())
}

fn use_template(options: &FlakeOptions) -> Result<String, Box<dyn std::error::Error>> {
  let manifest_dir = env!("CARGO_MANIFEST_DIR");
  let pattern = format!("{}/templates/*.txt", manifest_dir);
  let tera = Tera::new(&pattern)?;

  let mut context = Context::new();
  context.insert("description", &options.description);
  context.insert("enviroment", &options.enviroment);
  context.insert("commands", &options.commands);
  context.insert("packages", &options.packages);

  Ok(tera.render("flake_template.txt", &context)?)
}

fn write_file(data: &String) {
  match fs::write("flake.nix", data) {
    Ok(value) => value,
    Err(_) => {
      return;
    }
  };
  println!("Flake file generated. ⸜(｡˃ ᵕ ˂ )⸝♡")
}
