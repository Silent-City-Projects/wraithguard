use regex::Regex;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
};

mod default_files;

enum HelpMessage {
    Standard,
    NewProject,
}

enum ActionSelected {
    NewProject(String),
}

#[derive(Debug, thiserror::Error, PartialEq)]
enum WraithguardError {
    #[error("Inscufficent privileges to access working directory, or it doesn't exist")]
    BadWorkingDir,
    #[error(
        "Invalid Name. Projects and unit names can only have letters, numbers, dashes, and underscores"
    )]
    BadName,
    #[error("{message}\nPath: {path}\nCause: {error_msg}")]
    IoError {
        message: String,
        path: String,
        error_msg: String,
    },
    #[error("{message}\nCause: {error_msg}")]
    ExternalCommandError { message: String, error_msg: String },
    #[error("The working directory does not appear to be a Wraithguard project")]
    ProjectDirNotFound,
}

fn main() {
    let args = env::args();
    let working_dir: PathBuf;
    match env::current_dir() {
        Ok(dir_path) => working_dir = dir_path,
        Err(_) => {
            println!("{}", WraithguardError::BadWorkingDir);
            return;
        }
    }
    match select_action(args) {
        None => return,
        Some(ActionSelected::NewProject(name)) => match new_project(&working_dir, &name) {
            Ok(_) => {
                println!("New project '{}' created", name);
                return;
            }
            Err(e) => {
                println!("{}", e);
            }
        },
    }
}
// TODO: make this take a Vec<String> instead so we can test it.
// Also, it might be better for this to not print the help message directly and instead return a help enum
fn select_action(arguments: env::Args) -> Option<ActionSelected> {
    let mut args = arguments;
    //arg 0 is path to executable
    args.next();
    let arg1 = args.next().unwrap_or("help".to_owned()).to_lowercase();
    match arg1.as_str() {
        "help" => {
            print_help(HelpMessage::Standard);
            return None;
        }
        "new" => {
            let arg2 = args.next().unwrap_or("help".to_owned()).to_lowercase();
            if args.next() != None || arg2 == "help" {
                print_help(HelpMessage::NewProject);
                return None;
            } else {
                return Some(ActionSelected::NewProject(arg2));
            }
        }
        &_ => {
            print_help(HelpMessage::Standard);
            return None;
        }
    }
}

fn new_project(working_dir_path: &Path, project_name: &str) -> Result<(), WraithguardError> {
    let name_regex = Regex::new(r"(?i)^[a-z1-9_-]*$").expect("Bad regex, idiot programmer");
    if !name_regex.is_match(project_name) {
        return Err(WraithguardError::BadName);
    }
    let mut project_dir = working_dir_path.to_owned();
    project_dir.push(project_name);

    if let Err(e) = fs::create_dir(&project_dir) {
        return Err(WraithguardError::IoError {
            message: "Cannot create project directory".to_owned(),
            path: project_dir.display().to_string(),
            error_msg: e.to_string(),
        });
    }
    if let Err(e) = env::set_current_dir(&project_dir) {
        return Err(WraithguardError::IoError {
            message: "Failed to change working directory".to_string(),
            path: project_dir.display().to_string(),
            error_msg: e.to_string(),
        });
    }
    if let Err(e) = process::Command::new("git").arg("init").output() {
        return Err(WraithguardError::ExternalCommandError {
            message: "Failed to run Git init".to_string(),
            error_msg: e.to_string(),
        });
    }

    //CREATE DEFAULT PROJECT FILES HERE:

    match fs::File::create(".gitignore") {
        Err(e) => {
            return Err(WraithguardError::IoError {
                message: "Failed to create a file in project".to_string(),
                path: project_dir.display().to_string(),
                error_msg: e.to_string(),
            });
        }
        Ok(git_ignore) => {
            let mut writer = io::BufWriter::new(git_ignore);
            for line in default_files::GitIgnore::default().content {
                if let Err(e) = writer.write(line.as_bytes()) {
                    return Err(WraithguardError::IoError {
                        message: "Cannot write to file".to_string(),
                        path: project_dir.join("gitignore").display().to_string(),
                        error_msg: e.to_string(),
                    });
                };
            }
        }
    }
    new_uint(project_name, &project_dir)?;
    Ok(())
}

fn new_uint(unit_name: &str, unit_path: &Path) -> Result<(), WraithguardError> {
    let name_regex = Regex::new(r"(?i)^[a-z1-9_-]*$").expect("Bad regex, idiot programmer");
    if !name_regex.is_match(unit_name) {
        return Err(WraithguardError::BadName);
    }
    let mut unit_dir = unit_path.to_owned();

    //TODO: check for an actual Wraithguard file. Probably config?
    if !unit_dir.join(".gitignore").exists() {
        return Err(WraithguardError::ProjectDirNotFound);
    }

    unit_dir.push(unit_name);
    if let Err(e) = fs::create_dir(&unit_dir) {
        return Err(WraithguardError::IoError {
            message: "Cannot create unit directory".to_owned(),
            path: unit_dir.display().to_string(),
            error_msg: e.to_string(),
        });
    }

    Ok(())
}

fn print_help(which: HelpMessage) {
    println!("=== Wraithguard Mod Builder v0.1 ===\n");
    match which {
        HelpMessage::Standard => {
            println!("Use 'new' to create a new project");
            println!("Use 'help' to print this message");
        }
        HelpMessage::NewProject => {
            println!("Usage: wraithguard new [project name]");
            println!("Project names can only contain letters, numbers, dashes, or underscores.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_new_project_name() {
        let test = new_project(Path::new("./test"), "InvalidName%");
        assert_eq!(test, Err(WraithguardError::BadName))
    }
    #[test]
    fn invalid_project_permissions() {
        let test = new_project(Path::new("/this/does/not/exist"), "a_name");
        assert_eq!(
            test,
            Err(WraithguardError::IoError {
                message: "Cannot create project directory".to_owned(),
                path: "/this/does/not/exist/a_name".to_owned(),
                error_msg: "No such file or directory (os error 2)".to_owned()
            })
        )
    }
    /*
    fn print_help_action() {
        let args: env::Args = vec!["help".to_owned()].into();
        select_action(arguments)
    }
    */
}
