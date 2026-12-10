use anyhow::Result;
use csv::Writer;
use std::fs::File;
use std::io;
use std::io::Write;

pub fn write_output(path: Option<&str>, header: &[String], rows: &[Vec<String>]) -> Result<()> {
    let out: Box<dyn Write> = match path {
        Some(p) => Box::new(File::create(p)?),
        None => Box::new(io::stdout()),
    };
    let mut wtr = Writer::from_writer(out);
    wtr.write_record(header)?;
    for row in rows {
        wtr.write_record(row)?;
    }
    wtr.flush()?;
    Ok(())
}
