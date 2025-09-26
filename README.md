# Dynamic Plugin Loading in Rust

This project demonstrates how to implement dynamic module loading in Rust, where both the main program and plugins are written in Rust.

## Overview

The project consists of three main components:

1. **Shared Library** (`shared/`) - Defines the common interface (`Plugin` trait) that plugins must implement
2. **Plugin** (`plugin/`) - A dynamic library that implements the plugin interface
3. **Main Program** (`main-program/`) - The host application that loads and uses plugins at runtime

## Project Structure

```
rs-plugin/
├── Cargo.toml                 # Workspace configuration
├── README.md                  # This file
├── shared/                    # Shared interface library
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs            # Plugin trait definition
├── plugin/                    # Example plugin (reverse string)
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs            # Plugin implementation
└── main-program/              # Host application
    ├── Cargo.toml
    └── src/
        └── main.rs           # Dynamic loading logic
```

## Building

### Build All Components

From the project root directory:

```bash
cargo build --release
```

This will build:
- The shared library
- The plugin as a dynamic library (`.so` on Linux, `.dylib` on macOS, `.dll` on Windows)
- The main program executable

### Build Individual Components

```bash
# Build only the main program
cargo build --release -p main-program

# Build only the plugin
cargo build --release -p reverse_plugin

# Build only the shared library
cargo build --release -p shared
```

## Running

After building, run the main program with the path to the plugin:

### Linux/macOS

```bash
./target/release/main-program ./target/release/libreverse_plugin.so
```

### Windows

```bash
./target/release/main-program.exe ./target/release/reverse_plugin.dll
```

## How It Works

### 1. Shared Interface

The `shared` crate defines a `Plugin` trait that all plugins must implement:

```rust
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn execute(&self, input: &str) -> String;
    fn description(&self) -> &str;
}
```

### 2. Plugin Implementation

The plugin implements the `Plugin` trait and exports a C-compatible function:

```rust
#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(ReversePlugin)
}
```

The `#[no_mangle]` attribute prevents Rust from mangling the function name, making it discoverable by the dynamic loader.

### 3. Dynamic Loading

The main program uses the `libloading` crate to:
1. Load the dynamic library at runtime
2. Find the `create_plugin` symbol
3. Call the function to get a plugin instance
4. Use the plugin through the shared trait interface

## Example Output

```
Loading plugin from: ./target/release/libreverse_plugin.so

=== Plugin Information ===
Name: Reverse Plugin
Version: 1.0.0
Description: A plugin that reverses the input string

=== Testing Plugin ===
Input: 'Hello, World!'
Output: 'Reversed: !dlroW ,olleH'

Input: 'Rust is awesome'
Output: 'Reversed: emosewa si tsuR'

Input: 'Dynamic loading works!'
Output: 'Reversed: !skrow gnidaol cimanyD'

Input: '12345'
Output: 'Reversed: 54321'

=== Interactive Mode ===
Enter text to process (or 'quit' to exit):
> test
Result: Reversed: tset
> quit
Goodbye!
```

## Creating Additional Plugins

To create a new plugin:

1. Create a new directory for your plugin
2. Add it to the workspace members in the root `Cargo.toml`
3. Create a `Cargo.toml` with `crate-type = ["cdylib"]`
4. Implement the `Plugin` trait
5. Export a `create_plugin` function with `#[no_mangle]` and `extern "C"`

Example plugin structure:

```rust
use shared::Plugin;

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn name(&self) -> &str { "My Plugin" }
    fn version(&self) -> &str { "1.0.0" }
    fn description(&self) -> &str { "Description of my plugin" }
    
    fn execute(&self, input: &str) -> String {
        // Your plugin logic here
        format!("Processed: {}", input)
    }
}

#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(MyPlugin)
}
```

## Safety Considerations

- The example uses `unsafe` code for dynamic loading, which is necessary for this functionality
- The `Plugin` trait requires `Send + Sync` to ensure thread safety
- Plugin functions are exported with C ABI for compatibility
- Memory management is handled through Rust's `Box<dyn Plugin>`

## Dependencies

- `libloading`: For dynamic library loading
- `shared`: Internal crate for the plugin interface

## Platform Compatibility

This example works on:
- Linux (`.so` files)
- macOS (`.dylib` files)  
- Windows (`.dll` files)

The file extension for dynamic libraries varies by platform, but the code handles this automatically through the build system.