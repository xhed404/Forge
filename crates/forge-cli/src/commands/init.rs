use crate::Result;
use std::{fs, path::Path};

pub fn run(project: &Path) -> Result<()> {
    let forge = project.join(".forge");
    fs::create_dir_all(forge.join("cache"))?;
    fs::create_dir_all(forge.join("index"))?;
    fs::create_dir_all(forge.join("logs"))?;
    fs::write(forge.join("config.toml"), default_config())?;
    fs::write(forge.join("rules.forge"), "")?;
    println!("initialized {}", forge.display());
    Ok(())
}

fn default_config() -> &'static str {
    "[project]\nname = \"forge-project\"\nlanguages = [\"rust\", \"c\", \"cpp\"]\n\n[index]\ninclude = [\"src\"]\nexclude = [\"target\", \"build\", \"vendor\", \"node_modules\", \".git\"]\nmax_file_size = \"10MB\"\nfollow_symlinks = false\n"
}
