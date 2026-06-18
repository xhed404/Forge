use crate::Result;

#[allow(dead_code)]
pub fn print(value: &str) -> Result<()> {
    println!("{}", value);
    Ok(())
}
