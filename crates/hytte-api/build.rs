use std::error::Error;
use std::path::Path;
use std::{env, fs, iter};

use schemars::schema::{InstanceType, RootSchema, Schema, SchemaObject};
use serde_json::{Value, json};
use typify::{TypeSpace, TypeSpaceImpl, TypeSpacePatch, TypeSpaceSettings};

const OPENAPI: &str = "../../openapi.json";

const FROM_CORE: [&str; 7] = [
    "Moment",
    "Repeat",
    "RepeatEnd",
    "Rule",
    "Schedule",
    "Span",
    "Zone",
];

const WITH_DEFAULT: [&str; 2] = ["Inbox", "Sidebar"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed={OPENAPI}");
    println!("cargo::rerun-if-changed=build.rs");
    let openapi: Value = serde_json::from_str(&fs::read_to_string(OPENAPI)?)?;
    let schemas = openapi
        .pointer("/components/schemas")
        .ok_or("the API description has no schemas")?
        .to_string()
        .replace("#/components/schemas/", "#/definitions/");
    let schemas: Value = serde_json::from_str(&schemas)?;
    let root: RootSchema = serde_json::from_value(json!({ "definitions": schemas }))?;

    let mut settings = TypeSpaceSettings::default();
    for (name, schema) in &root.definitions {
        settings.with_patch(name, &derives(name, schema));
    }
    for name in FROM_CORE {
        settings.with_replacement(name, format!("hytte_core::{name}"), iter::empty());
    }
    settings.with_replacement("Project", "crate::Project", iter::empty());
    settings.with_replacement("NewsNewsContent", "crate::News", iter::empty());
    settings.with_conversion(
        SchemaObject {
            instance_type: Some(InstanceType::String.into()),
            format: Some("date".to_owned()),
            ..SchemaObject::default()
        },
        "hytte_core::Date",
        [TypeSpaceImpl::Display, TypeSpaceImpl::FromStr].into_iter(),
    );
    let mut types = TypeSpace::new(&settings);
    types.add_root_schema(root)?;
    let file = syn::parse2(types.to_stream()?)?;
    let out = Path::new(&env::var("OUT_DIR")?).join("types.rs");
    fs::write(out, prettyplease::unparse(&file))?;
    Ok(())
}

fn derives(name: &str, schema: &Schema) -> TypeSpacePatch {
    let mut patch = TypeSpacePatch::default();
    patch.with_derive("PartialEq").with_derive("Eq");
    let format = match schema {
        Schema::Object(object) => object.format.as_deref(),
        Schema::Bool(_) => None,
    };
    if format == Some("uuid") {
        patch.with_derive("Copy");
    }
    if WITH_DEFAULT.contains(&name) {
        patch.with_derive("Default");
    }
    patch
}
