pub mod ast;
pub mod parser;
pub mod generator;

use anyhow::Result;
use std::path::Path;

use ast::BuildSpec;
use parser::RiverParser;
use generator::TemplateGenerator;

pub struct RiverDsl {
    parser: RiverParser,
    generator: TemplateGenerator,
}

impl RiverDsl {
    pub fn new() -> Self {
        Self {
            parser: RiverParser::new(),
            generator: TemplateGenerator::new(),
        }
    }

    pub async fn parse_build_file(&self, path: &Path) -> Result<BuildSpec> {
        let content = tokio::fs::read_to_string(path).await?;
        self.parser.parse(&content)
    }

    pub fn generate_template(&self, name: &str, template: Option<&str>) -> Result<String> {
        self.generator.generate(name, template)
    }
}