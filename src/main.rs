use std::path::Path;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::time::Duration;

use color_eyre::{eyre::Context, Result};
use ratatui::{
    crossterm::event::{self, Event, KeyCode},
    widgets::Paragraph,
    DefaultTerminal, Frame,
};

// will use Ratatui (for tui) and serde (for (de)serialization)

struct Task {
    index: usize,
    description: String,
    completed: bool,
}

enum Action {
    Add { description: String },
    Remove { index: usize },
    Edit { index: usize, new_content: String } ,
    Completed { index: usize },
}


fn check_file_exists() -> io::Result<bool> {
    let path = Path::new("tasks.txt");
        match path.try_exists() {
            Ok(exists) => {
                if exists {
                    println!("exists.");
                } else {
                    println!("does not exist.");
                }
            }
            Err(e) => {
                eprintln!("Error checking existence. {}", e);
            }
        }
        
    Ok(true)
}

fn create_file() -> io::Result<File> {
    let path = "tasks.txt";
    let file = File::create(path);
    
    match file {
        Ok(f) => {
            println!("Successfully created file: {}", path);
            return Ok(f);
        }
        Err(e) => {
            eprintln!("Failed to create file: {}. Error: {}", path, e);
            return Err(e);
        }
    }
}

fn edit_file(action: Action) {

    match action {
        Action::Add { description } => {
            todo!()
        }
        Action::Remove { index } => {
            todo!()
        }
        Action::Edit { index, new_content } => {
            todo!()
        }
        Action::Completed { index } => {
            todo!()
        }
    }
}

fn read_file() -> Result<Vec<String>, io::Error> {
    let path = Path::new("tasks.txt");
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    
    let mut tasks: Vec<String> = vec![];
    
    for lines in reader.lines() {
        let line = lines?;
        tasks.push(line);
    }
    Ok(tasks)
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let app_result = run(terminal).context("app loop failed");
    ratatui::restore();
    app_result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(draw)?;
        if should_quit()? {
            break;
        }
    }
    Ok(())
}

fn draw(frame: &mut Frame) {
    let greeting = Paragraph::new("Welcome to Rstick! (press 'q' to quit)");
    frame.render_widget(greeting, frame.area());
}

fn should_quit() -> Result<bool> {
    if event::poll(Duration::from_millis(250)).context("event poll failed")? {
        if let Event::Key(key) = event::read().context("event read failed")? {
            return Ok(KeyCode::Char('q') == key.code);
        }
    }
    Ok(false)
}
