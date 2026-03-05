use crate::database::{open_db_readonly, search};

pub fn run(query: &str, limit: usize) {
    let conn = match open_db_readonly() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    match search(&conn, query, limit) {
        Ok(results) => {
            match serde_json::to_string_pretty(&results) {
                Ok(json) => println!("{}", json),
                Err(e) => {
                    eprintln!("Error: failed to serialize results: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Error: search failed: {}", e);
            std::process::exit(1);
        }
    }
}
