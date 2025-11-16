use anyhow::Result;
use nom::{
    branch::alt,
    bytes::complete::{tag, take_until},
    character::complete::{alphanumeric1, char, multispace0, space0},
    combinator::{map, recognize},
    multi::{many0, separated_list0},
    sequence::{delimited, pair, preceded},
    IResult,
};
use std::collections::HashMap;

use super::ast::*;

pub struct RiverParser;

impl RiverParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, input: &str) -> Result<BuildSpec> {
        let (_, build_spec) = parse_build_spec(input)
            .map_err(|e| anyhow::anyhow!("Parse error: {}", e))?;
        Ok(build_spec)
    }
}

pub fn parse_build_spec(input: &str) -> IResult<&str, BuildSpec> {
    let (input, blocks) = many0(preceded(multispace0, parse_block))(input)?;
    
    let mut build_spec = BuildSpec::default();
    
    for block in blocks {
        match block {
            Block::Project(config) => {
                build_spec.project = config;
            },
            Block::Dependencies(deps) => build_spec.dependencies = deps,
            Block::Tasks(tasks) => build_spec.tasks = tasks,
            Block::Testing(config) => build_spec.testing = config,
            Block::Packaging(config) => build_spec.packaging = config,
        }
    }
    
    Ok((input, build_spec))
}

fn parse_block(input: &str) -> IResult<&str, Block> {
    alt((
        map(parse_project_block, Block::Project),
        map(parse_dependencies_block, Block::Dependencies),
        map(parse_tasks_block, Block::Tasks),
        map(parse_testing_block, Block::Testing),
        map(parse_packaging_block, Block::Packaging),
    ))(input)
}

fn parse_project_block(input: &str) -> IResult<&str, ProjectConfig> {
    let (input, _) = tag("project")(input)?;
    let (input, _) = multispace0(input)?;
    let (input, body) = delimited(
        char('{'),
        parse_project_body,
        preceded(multispace0, char('}'))
    )(input)?;
    Ok((input, body))
}

fn parse_project_body(input: &str) -> IResult<&str, ProjectConfig> {
    let (input, properties) = many0(preceded(multispace0, parse_project_property))(input)?;
    
    let mut config = ProjectConfig::default();
    
    for prop in properties {
        match prop {
            ProjectProperty::Name(name) => {
                config.name = name;
            },
            ProjectProperty::Version(version) => {
                config.version = version;
            },
            ProjectProperty::Description(desc) => config.description = Some(desc),
            ProjectProperty::Authors(authors) => config.authors = authors,
            ProjectProperty::Language(lang) => config.language = lang,
            ProjectProperty::SourceDirs(dirs) => config.source_dirs = dirs,
            ProjectProperty::OutputDir(dir) => config.output_dir = dir,
        }
    }
    
    Ok((input, config))
}

fn parse_project_property(input: &str) -> IResult<&str, ProjectProperty> {
    alt((
        map(
            preceded(tag("name"), preceded(space0, preceded(char('='), preceded(space0, parse_string)))),
            ProjectProperty::Name
        ),
        map(
            preceded(tag("version"), preceded(space0, preceded(char('='), preceded(space0, parse_string)))),
            ProjectProperty::Version
        ),
        map(
            preceded(tag("description"), preceded(space0, preceded(char('='), preceded(space0, parse_string)))),
            ProjectProperty::Description
        ),
        map(
            preceded(tag("language"), preceded(space0, preceded(char('='), preceded(space0, parse_string)))),
            ProjectProperty::Language
        ),
        map(
            preceded(tag("output_dir"), preceded(space0, preceded(char('='), preceded(space0, parse_string)))),
            ProjectProperty::OutputDir
        ),
        map(
            preceded(tag("authors"), preceded(space0, preceded(char('='), preceded(space0, parse_string_array)))),
            ProjectProperty::Authors
        ),
        map(
            preceded(tag("source_dirs"), preceded(space0, preceded(char('='), preceded(space0, parse_string_array)))),
            ProjectProperty::SourceDirs
        ),
    ))(input)
}

fn parse_dependencies_block(input: &str) -> IResult<&str, Vec<Dependency>> {
    let (input, _) = tag("dependencies")(input)?;
    let (input, _) = multispace0(input)?;
    let (input, deps) = delimited(
        char('{'),
        many0(preceded(multispace0, parse_dependency)),
        preceded(multispace0, char('}'))
    )(input)?;
    Ok((input, deps))
}

fn parse_dependency(input: &str) -> IResult<&str, Dependency> {
    let (input, name) = parse_string(input)?;
    let (input, _) = multispace0(input)?;
    let (input, version) = parse_string(input)?;
    
    Ok((input, Dependency {
        name,
        version,
        source: DependencySource::Registry {
            url: "https://registry.river-lang.org".to_string()
        },
        scope: DependencyScope::Runtime,
    }))
}

fn parse_tasks_block(input: &str) -> IResult<&str, HashMap<String, Task>> {
    let (input, _) = tag("tasks")(input)?;
    let (input, _) = multispace0(input)?;
    let (input, tasks) = delimited(
        char('{'),
        many0(preceded(multispace0, parse_task)),
        preceded(multispace0, char('}'))
    )(input)?;
    
    let mut task_map = HashMap::new();
    for task in tasks {
        task_map.insert(task.name.clone(), task);
    }
    
    Ok((input, task_map))
}

fn parse_task(input: &str) -> IResult<&str, Task> {
    let (input, name) = parse_identifier(input)?;
    let (input, _) = multispace0(input)?;
    let (input, fields) = delimited(
        char('{'),
        many0(preceded(multispace0, parse_task_field)),
        preceded(multispace0, char('}'))
    )(input)?;
    
    let mut task = Task {
        name,
        description: None,
        commands: Vec::new(),
        depends_on: Vec::new(),
        inputs: Vec::new(),
        outputs: Vec::new(),
        parallel: false,
    };
    
    for field in fields {
        match field {
            TaskField::Description(desc) => task.description = Some(desc),
            TaskField::Commands(commands) => task.commands = commands,
            TaskField::DependsOn(deps) => task.depends_on = deps,
            TaskField::Inputs(inputs) => task.inputs = inputs,
            TaskField::Outputs(outputs) => task.outputs = outputs,
            TaskField::Parallel(parallel) => task.parallel = parallel,
        }
    }
    
    Ok((input, task))
}

#[derive(Debug)]
enum TaskField {
    Description(String),
    Commands(Vec<Command>),
    DependsOn(Vec<String>),
    Inputs(Vec<String>),
    Outputs(Vec<String>),
    Parallel(bool),
}

fn parse_task_field(input: &str) -> IResult<&str, TaskField> {
    alt((
        map(
            pair(tag("description"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string)))),
            |(_, desc)| TaskField::Description(desc)
        ),
        map(
            pair(tag("commands"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_command_list)))),
            |(_, commands)| TaskField::Commands(commands)
        ),
        map(
            pair(tag("depends_on"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string_list)))),
            |(_, deps)| TaskField::DependsOn(deps)
        ),
        map(
            pair(tag("inputs"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string_list)))),
            |(_, inputs)| TaskField::Inputs(inputs)
        ),
        map(
            pair(tag("outputs"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string_list)))),
            |(_, outputs)| TaskField::Outputs(outputs)
        ),
        map(
            pair(tag("parallel"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_boolean)))),
            |(_, parallel)| TaskField::Parallel(parallel)
        ),
    ))(input)
}

fn parse_string_list(input: &str) -> IResult<&str, Vec<String>> {
    delimited(
        char('['),
        separated_list0(
            preceded(multispace0, char(',')),
            preceded(multispace0, parse_string)
        ),
        preceded(multispace0, char(']'))
    )(input)
}

fn parse_command_list(input: &str) -> IResult<&str, Vec<Command>> {
    delimited(
        char('['),
        separated_list0(
            preceded(multispace0, char(',')),
            preceded(multispace0, parse_command)
        ),
        preceded(multispace0, char(']'))
    )(input)
}

fn parse_command(input: &str) -> IResult<&str, Command> {
    let (input, _) = char('{')(input)?;
    let (input, _) = multispace0(input)?;
    let (input, fields) = separated_list0(
        preceded(multispace0, char(',')),
        preceded(multispace0, parse_command_field)
    )(input)?;
    let (input, _) = multispace0(input)?;
    let (input, _) = char('}')(input)?;
    
    let mut action = CommandAction::Custom("".to_string());
    let mut args = Vec::new();
    
    for field in fields {
        match field {
            CommandField::Action(a) => action = a,
            CommandField::Args(a) => args = a,
        }
    }
    
    Ok((input, Command {
        action,
        args,
        env: HashMap::new(),
        working_dir: None,
    }))
}

#[derive(Debug)]
enum CommandField {
    Action(CommandAction),
    Args(Vec<String>),
}

fn parse_command_field(input: &str) -> IResult<&str, CommandField> {
    alt((
        map(
            pair(tag("action"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_command_action)))),
            |(_, action)| CommandField::Action(action)
        ),
        map(
            pair(tag("inputs"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string_list)))),
            |(_, inputs)| CommandField::Args(inputs)  // For now, treat inputs as args
        ),
        map(
            pair(tag("outputs"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string_list)))),
            |(_, _outputs)| CommandField::Args(Vec::new())  // Ignore outputs for now
        ),
        map(
            pair(tag("args"), preceded(multispace0, preceded(char('='), preceded(multispace0, parse_string_list)))),
            |(_, args)| CommandField::Args(args)
        ),
    ))(input)
}

fn parse_command_action(input: &str) -> IResult<&str, CommandAction> {
    let (input, action_str) = parse_string(input)?;
    let action = match action_str.as_str() {
        "compile" => CommandAction::Compile,
        "execute" => CommandAction::Execute,
        "copy" => CommandAction::Copy,
        _ => CommandAction::Custom(action_str),
    };
    Ok((input, action))
}

fn parse_boolean(input: &str) -> IResult<&str, bool> {
    alt((
        map(tag("true"), |_| true),
        map(tag("false"), |_| false),
    ))(input)
}

fn parse_testing_block(input: &str) -> IResult<&str, TestConfig> {
    let (input, _) = tag("testing")(input)?;
    let (input, _) = multispace0(input)?;
    let (input, _) = delimited(
        char('{'),
        multispace0,
        preceded(multispace0, char('}'))
    )(input)?;
    Ok((input, TestConfig::default()))
}

fn parse_packaging_block(input: &str) -> IResult<&str, PackageConfig> {
    let (input, _) = tag("packaging")(input)?;
    let (input, _) = multispace0(input)?;
    let (input, _) = delimited(
        char('{'),
        multispace0,
        preceded(multispace0, char('}'))
    )(input)?;
    Ok((input, PackageConfig::default()))
}

fn parse_string(input: &str) -> IResult<&str, String> {
    let (input, content) = delimited(char('"'), take_until("\""), char('"'))(input)?;
    Ok((input, content.to_string()))
}

fn parse_string_array(input: &str) -> IResult<&str, Vec<String>> {
    let (input, strings) = delimited(
        char('['),
        separated_list0(
            delimited(multispace0, char(','), multispace0),
            parse_string
        ),
        char(']')
    )(input)?;
    Ok((input, strings))
}

fn parse_identifier(input: &str) -> IResult<&str, String> {
    let (input, id) = recognize(pair(
        alt((alphanumeric1, tag("_"))),
        many0(alt((alphanumeric1, tag("_"), tag("-"))))
    ))(input)?;
    Ok((input, id.to_string()))
}

#[derive(Debug)]
enum Block {
    Project(ProjectConfig),
    Dependencies(Vec<Dependency>),
    Tasks(HashMap<String, Task>),
    Testing(TestConfig),
    Packaging(PackageConfig),
}

#[derive(Debug)]
enum ProjectProperty {
    Name(String),
    Version(String),
    Description(String),
    Authors(Vec<String>),
    Language(String),
    SourceDirs(Vec<String>),
    OutputDir(String),
}