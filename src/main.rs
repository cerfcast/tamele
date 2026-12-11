use std::{
    collections::HashMap,
    fs::OpenOptions,
    io::{BufReader, Write},
    path::Path,
};

use brooks_lib::{
    environment::scope::Scope,
    mel::{
        interpreter::values::{StructValue, Value},
        testsuite::{
            Test,
            TestFailure::{Semantics, Syntax},
            TestResult, TestSuite,
        },
        types::{Struct, Type},
    },
};
use clap::{ArgAction, Parser, Subcommand};
use clio::ClioPath;
use flexi_logger::{LogSpecification, Logger};
use log::{LevelFilter, error};

#[derive(Parser)]
struct App {
    #[arg(long, action=ArgAction::Count)]
    debug: u8,

    #[arg(long)]
    test_file: ClioPath,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Verify {},
    Seed {},
}

fn check_struct_value(
    fields: &HashMap<String, Value>,
    tpe: &Struct,
    tpes: &Scope<Type>,
) -> Result<(), std::io::Error> {
    let mut result_value = StructValue::new(tpe.clone());
    for (name, value) in fields {
        result_value
            .insert_field(name, value.clone())
            .map_err(|e| {
                std::io::Error::other(format!(
                    "Error setting field ({name}) from the value of type {tpe}: {e}."
                ))
            })?;
    }

    if let Some(found_type) = tpes.lookup(&tpe.name) {
        if found_type != Type::Struct(tpe.clone()) {
            return Err(std::io::Error::other(format!(
                "The type {found_type} of a value does not match the test suite's declared type {tpe}."
            )));
        }
    } else {
        return Err(std::io::Error::other(format!(
            "The type {} of a value is not declared in the test suite's types.",
            tpe.name
        )));
    }
    Ok(())
}

fn verify(path: &Path) -> Result<(), std::io::Error> {
    let test_file = OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(|e| std::io::Error::other(format!("Error opening test file {:?}: {}", path, e)))?;

    let test_file_reader = BufReader::new(test_file);
    let suite: TestSuite = serde_json::from_reader(test_file_reader)?;

    let (tests, types) = (suite.tests, suite.types);

    for test in tests {
        if let TestResult::Success(Value::Struct(StructValue { fields, tpe })) = test.outcome {
            check_struct_value(&fields, &tpe, &types)?
        }

        for context_value in test.context.items.values() {
            if let Value::Struct(StructValue { fields, tpe }) = context_value {
                check_struct_value(fields, tpe, &types)?
            }
        }
    }
    Ok(())
}

fn seed(path: &Path) -> Result<(), std::io::Error> {
    let mut seed_file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| {
            std::io::Error::other(format!(
                "Error opening {:?} exclusively for creation: {}",
                path, e
            ))
        })?;

    let mut types = Scope::<Type>::default();
    let mut tests = Vec::<Test>::new();

    // Using a user-defined type.
    {
        let mut reqs = Struct::new("Req");
        reqs.insert_field("incoming", Type::Boolean);
        let mut reqsv = StructValue::new(reqs.clone());
        reqsv
            .insert_field("incoming", Value::Boolean(true))
            .unwrap();

        types = types.insert("Req", Type::Struct(reqs));

        let values = Scope::<Value>::default();
        let values = values.insert("req", Value::Struct(reqsv));

        let test = Test {
            source: "req.incoming".to_string(),
            description: "Using a user-defined type.".to_string(),
            context: values,
            outcome: TestResult::Success(Value::Boolean(true)),
        };

        tests.push(test);
    }

    // Using math operator!
    {
        let test = Test {
            source: "5 + 4".to_string(),
            description: "Math type".to_string(),
            context: Scope::<Value>::default(),
            outcome: TestResult::Success(Value::Integer(9)),
        };

        tests.push(test);
    }

    // Using boolean operator!
    {
        let test = Test {
            source: "true && false".to_string(),
            description: "Boolean type".to_string(),
            context: Scope::<Value>::default(),
            outcome: TestResult::Success(Value::Boolean(false)),
        };

        tests.push(test);
    }

    // Syntax error
    {
        let test = Test {
            source: "true and".to_string(),
            description: "Syntax error".to_string(),
            context: Scope::<Value>::default(),
            outcome: TestResult::Failure(Syntax),
        };

        tests.push(test);
    }

    // Semantic error
    {
        let test = Test {
            source: "5 < false".to_string(),
            description: "Semantic error".to_string(),
            context: Scope::<Value>::default(),
            outcome: TestResult::Failure(Semantics),
        };

        tests.push(test);
    }

    let ts = TestSuite { types, tests };

    let seed_value = serde_json::to_string_pretty(&ts)?;

    seed_file.write_all(&seed_value.into_bytes())
}

#[derive(Debug, Clone)]
enum AppDebugLevel {
    Error,
    Warn,
    Info,
    Debug,
}

impl From<u8> for AppDebugLevel {
    fn from(value: u8) -> Self {
        if value >= 3 {
            Self::Debug
        } else if value >= 2 {
            Self::Info
        } else if value >= 1 {
            Self::Warn
        } else {
            Self::Error
        }
    }
}

impl From<AppDebugLevel> for LevelFilter {
    fn from(value: AppDebugLevel) -> Self {
        match value {
            AppDebugLevel::Error => LevelFilter::Error,
            AppDebugLevel::Warn => LevelFilter::Warn,
            AppDebugLevel::Info => LevelFilter::Info,
            AppDebugLevel::Debug => LevelFilter::Debug,
        }
    }
}

fn main() {
    let App {
        debug: raw_debug,
        test_file,
        command,
    } = App::parse();

    let debug_level: AppDebugLevel = raw_debug.into();
    let log_level: LevelFilter = debug_level.into();

    // First, setup logging.
    let mut log_builder = LogSpecification::builder();
    log_builder.default(log_level);
    let logger = Logger::with(log_builder.build());

    let _ = logger
        .start()
        .unwrap_or_else(|e| panic!("Logger initialization failed with {}", e));

    if let Err(e) = match command {
        Commands::Verify {} => verify(&test_file)
            .map_err(|e| std::io::Error::other(format!("verifying test file: {e}"))),
        Commands::Seed {} => seed(&test_file)
            .map_err(|e| std::io::Error::other(format!("seeding the test file: {e}"))),
    } {
        error!("An error occurred {e}");
    }
}
