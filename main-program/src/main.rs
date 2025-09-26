use libloading::{Library, Symbol};
use shared::{CreatePluginFn, Plugin, CREATE_PLUGIN_SYMBOL};
use std::env;
use std::path::Path;

fn main() {
    // Get plugin path from command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <plugin_path>", args[0]);
        eprintln!("Example: {} ./target/debug/libreverse_plugin.so", args[0]);
        std::process::exit(1);
    }

    let plugin_path = &args[1];

    println!("Loading plugin from: {}", plugin_path);

    // Load the dynamic library
    let result = load_and_use_plugin(plugin_path);
    match result {
        Ok(_) => println!("Plugin executed successfully!"),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn load_and_use_plugin(plugin_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Check if plugin file exists
    if !Path::new(plugin_path).exists() {
        return Err(format!("Plugin file not found: {}", plugin_path).into());
    }

    // Load the dynamic library
    unsafe {
        let lib = Library::new(plugin_path)?;

        // Get the symbol for the plugin creation function
        let create_plugin: Symbol<CreatePluginFn> = lib.get(CREATE_PLUGIN_SYMBOL.as_bytes())?;

        // Create an instance of the plugin
        let plugin = create_plugin();

        // Display plugin information
        println!("\n=== Plugin Information ===");
        println!("Name: {}", plugin.name());
        println!("Version: {}", plugin.version());
        println!("Description: {}", plugin.description());

        // Test the plugin functionality
        println!("\n=== Testing Plugin ===");
        let test_inputs = vec![
            "Hello, World!",
            "Rust is awesome",
            "Dynamic loading works!",
            "12345",
        ];

        for input in test_inputs {
            println!("Input: '{}'", input);
            let output = plugin.execute(input);
            println!("Output: '{}'", output);
            println!();
        }

        // Interactive mode
        println!("=== Interactive Mode ===");
        println!("Enter text to process (or 'quit' to exit):");

        loop {
            use std::io::{self, Write};

            print!("> ");
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();

            if input.is_empty() {
                continue;
            }

            if input.eq_ignore_ascii_case("quit") || input.eq_ignore_ascii_case("exit") {
                println!("Goodbye!");
                break;
            }

            let output = plugin.execute(input);
            println!("Result: {}", output);
        }
    }

    Ok(())
}
