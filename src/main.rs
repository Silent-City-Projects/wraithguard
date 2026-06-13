use regex::Regex;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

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
        "Invalid Project Name. Projects names can only have letters, numbers, dashes, and underscores"
    )]
    BadProjectName,
    #[error("Cannot create directory with path: {path:?}\nCause: {error_msg:?}")]
    IoCreateDir { path: String, error_msg: String },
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
// Also, it might be better for this to not print the help message directly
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
        return Err(WraithguardError::BadProjectName);
    }
    let mut project_dir = working_dir_path.to_owned();
    project_dir.push(project_name);
    match fs::create_dir(&project_dir) {
        Err(e) => {
            return Err(WraithguardError::IoCreateDir {
                path: project_dir.display().to_string(),
                error_msg: e.to_string(),
            });
        }
        Ok(_) => todo!(), //create .gitignore, any default config, and a unit with the same name as the project.
    }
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
        assert_eq!(test, Err(WraithguardError::BadProjectName))
    }
    #[test]
    fn invalid_project_permissions() {
        let test = new_project(Path::new("/this/does/not/exist"), "a_name");
        assert_eq!(
            test,
            Err(WraithguardError::IoCreateDir {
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
