use releasaurus_config::Config;
use schemars::schema_for;
use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let schema = schema_for!(Config);
    let schema_string = serde_json::to_string_pretty(&schema)?;
    fs::write("schema/schema.json", schema_string.as_bytes())?;
    Ok(())
}
