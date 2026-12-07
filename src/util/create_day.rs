use crate::days::get_day;
use anyhow::{Context, Result, bail};
use handlebars::Handlebars;
use regex::{Captures, RegexBuilder};
use serde_json::json;
use std::env::current_dir;
use std::fs::{read_to_string, write};

pub fn create_day(day: usize) -> Result<()> {
    let Err(_) = get_day(day) else {
        bail!("Day {} already exists!", day)
    };

    let main_dir = current_dir()?;
    let source_path = main_dir.join(format!("src/days/day{:02}.rs", day));
    let input_path = main_dir.join(format!("resources/day{:02}.txt", day));
    let module_path = main_dir.join("src/days.rs");

    if source_path.exists() {
        bail!("Source file for day {} already exists.", day);
    }
    if input_path.exists() {
        bail!("Input file for day {} already exists.", day);
    }

    let template = read_to_string(main_dir.join("resources/day.rs.hbs"))
        .with_context(|| "Failed to read days.rs.hbs template".to_string())?;
    let days_mod_content = read_to_string(&module_path)
        .with_context(|| format!("Failed to read module file {:?}", module_path))?;

    let import_regex = RegexBuilder::new("^([ \\t]*)(// « add day import »)")
        .multi_line(true)
        .build()?;
    let match_regex = RegexBuilder::new("^([ \\t]*)(// « add day match »)")
        .multi_line(true)
        .build()?;

    if !import_regex.is_match(days_mod_content.as_str()) {
        bail!("Could not find import comment in days module");
    }
    if !match_regex.is_match(days_mod_content.as_str()) {
        bail!("Could not find match comment in days module");
    }

    let res1 = import_regex.replace(days_mod_content.as_str(), |caps: &Captures| {
        format!(
            "{ws}mod day{day:02};\n{ws}use day{day:02}::DAY{day};\n{ws}{comm}",
            ws = &caps[1],
            comm = &caps[2],
            day = day
        )
    });
    let module_content = match_regex.replace(res1.as_ref(), |caps: &Captures| {
        format!(
            "{ws}{day} => Ok(DAY{day}),\n{ws}{comm}",
            ws = &caps[1],
            comm = &caps[2],
            day = day
        )
    });

    let handlebars = Handlebars::new();
    let day_content = handlebars.render_template(template.as_str(), &json!({ "day": day }))?;

    write(&input_path, "TODO: Add Content Here")
        .with_context(|| format!("Writing '{:?}'", input_path))?;
    write(&source_path, day_content).with_context(|| format!("Writing '{:?}'", source_path))?;
    write(&module_path, module_content.to_string())
        .with_context(|| format!("Writing '{:?}'", module_path))?;

    Ok(())
}
