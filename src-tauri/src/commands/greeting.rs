//! Temporary command retained from the Tauri template.
//!
//! Future commands stay thin: deserialize input, delegate to an application
//! use case, and return a typed result or typed error.

/// Returns a greeting for the caller.
#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}! You've been greeted from Rust!")
}

#[cfg(test)]
mod tests {
    use super::greet;

    #[test]
    fn formats_the_greeting() {
        assert_eq!(greet("Orbit"), "Hello, Orbit! You've been greeted from Rust!");
    }
}
