use anyhow::Result;

pub struct TemplateGenerator;

impl TemplateGenerator {
    pub fn new() -> Self {
        Self
    }

    pub fn generate(&self, name: &str, template: Option<&str>) -> Result<String> {
        let template_name = template.unwrap_or("basic");
        
        match template_name {
            "basic" => self.generate_basic_template(name),
            "library" => self.generate_library_template(name),
            "application" => self.generate_application_template(name),
            "web" => self.generate_web_template(name),
            _ => self.generate_basic_template(name),
        }
    }

    fn generate_basic_template(&self, name: &str) -> Result<String> {
        Ok(format!(r#"project {{
    name = "{}"
    version = "0.1.0"
    description = "A Flow project"
    authors = ["Your Name <your.email@example.com>"]
    language = "flow"
    source_dirs = ["src"]
    output_dir = "build"
}}

dependencies {{
    "flow-std" "1.0.0"
}}

tasks {{
    build {{
        description = "Build the Flow project"
        commands = [
            {{ action = "compile", inputs = ["src/**/*.flow"], outputs = ["build/main"] }}
        ]
        parallel = true
    }}
    
    run {{
        description = "Run the Flow application"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["build/main"] }}
        ]
    }}
    
    test {{
        description = "Run Flow tests"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["build/test_runner"] }}
        ]
    }}
    
    clean {{
        description = "Clean build artifacts"
        commands = [
            {{ action = "custom", args = ["rm", "-rf", "build"] }}
        ]
    }}
}}

testing {{
    framework = "flow-test"
    test_dirs = ["tests"]
    parallel = true
    timeout = 30
    coverage = true
}}

packaging {{
    format = "tar"
    include = ["src/**/*.flow", "README.*", "LICENSE", "Flow.toml"]
    exclude = ["**/*.tmp", "build/**", "target/**"]
}}"#, name))
    }

    fn generate_library_template(&self, name: &str) -> Result<String> {
        Ok(format!(r#"project {{
    name = "{}"
    version = "0.1.0"
    description = "A Flow library"
    authors = ["Your Name <your.email@example.com>"]
    language = "flow"
    source_dirs = ["src", "lib"]
    output_dir = "build"
}}

dependencies {{
    "flow-std" "1.0.0"
}}

tasks {{
    build {{
        description = "Build the Flow library"
        commands = [
            {{ action = "compile", inputs = ["src/**/*.flow", "lib/**/*.flow"], outputs = ["lib/{}.so"] }}
        ]
        parallel = true
    }}
    
    test {{
        description = "Run Flow library tests"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["build/test_runner"] }}
        ]
    }}
    
    docs {{
        description = "Generate Flow documentation"
        commands = [
            {{ action = "custom", args = ["flowdoc", "src", "--output", "docs"] }}
        ]
    }}
}}

testing {{
    framework = "flow-test"
    test_dirs = ["tests", "integration"]
    parallel = true
    timeout = 60
    coverage = true
}}

packaging {{
    format = "tar"
    include = ["src/**/*.flow", "lib/**/*.flow", "docs/**", "README.*", "LICENSE", "Flow.toml"]
    exclude = ["**/*.tmp", "build/**", "target/**", "**/.DS_Store"]
}}"#, name, name))
    }

    fn generate_application_template(&self, name: &str) -> Result<String> {
        Ok(format!(r#"project {{
    name = "{}"
    version = "0.1.0"
    description = "A Flow application"
    authors = ["Your Name <your.email@example.com>"]
    language = "flow"
    source_dirs = ["src"]
    output_dir = "build"
}}

dependencies {{
    "flow-std" "1.0.0"
    "flow-cli" "2.1.0"
    "flow-json" "1.5.0"
}}

tasks {{
    build {{
        description = "Build the Flow application"
        commands = [
            {{ action = "compile", inputs = ["src/**/*.flow"], outputs = ["build/{}"] }}
        ]
        parallel = true
    }}
    
    run {{
        description = "Run the Flow application"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["build/{}"] }}
        ]
    }}
    
    test {{
        description = "Run Flow tests"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["build/test_runner"] }}
        ]
    }}
    
    install {{
        description = "Install the Flow application"
        depends_on = ["build"]
        commands = [
            {{ action = "copy", inputs = ["build/{}"], outputs = ["/usr/local/bin/{}"] }}
        ]
    }}
}}

testing {{
    framework = "flow-test"
    test_dirs = ["tests"]
    parallel = true
    timeout = 30
    coverage = false
}}

packaging {{
    format = "native"
    include = ["build/{}"]
    exclude = []
}}"#, name, name, name, name, name, name))
    }

    fn generate_web_template(&self, name: &str) -> Result<String> {
        Ok(format!(r#"project {{
    name = "{}"
    version = "0.1.0"
    description = "A Flow web application"
    authors = ["Your Name <your.email@example.com>"]
    language = "flow"
    source_dirs = ["src", "web"]
    output_dir = "dist"
}}

dependencies {{
    "flow-std" "1.0.0"
    "flow-web" "3.0.0"
    "flow-http" "2.5.0"
    "flow-json" "1.5.0"
}}

tasks {{
    build {{
        description = "Build the Flow web application"
        commands = [
            {{ action = "compile", inputs = ["src/**/*.flow"], outputs = ["dist/server"] }},
            {{ action = "copy", inputs = ["web/**"], outputs = ["dist/static/**"] }}
        ]
        parallel = true
    }}
    
    serve {{
        description = "Start the Flow development server"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["dist/server", "--dev"] }}
        ]
    }}
    
    test {{
        description = "Run Flow web tests"
        depends_on = ["build"]
        commands = [
            {{ action = "execute", args = ["dist/test_runner"] }}
        ]
    }}
    
    deploy {{
        description = "Deploy Flow web app to production"
        depends_on = ["build", "test"]
        commands = [
            {{ action = "custom", args = ["deploy.sh", "dist"] }}
        ]
    }}
}}

testing {{
    framework = "flow-web-test"
    test_dirs = ["tests", "integration"]
    parallel = true
    timeout = 60
    coverage = true
}}

packaging {{
    format = "zip"
    include = ["dist/**", "config/**", "Flow.toml"]
    exclude = ["**/*.log", "**/.env", "target/**"]
}}"#, name))
    }
}