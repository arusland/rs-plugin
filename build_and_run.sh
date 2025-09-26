#!/bin/bash

set -e  # Exit on error

echo "=== Building Dynamic Plugin Loading Example ==="
echo

# Build the entire workspace
echo "Building all components..."
cargo build --release

echo
echo "Build completed successfully!"
echo

# Determine the dynamic library extension based on OS
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    PLUGIN_EXT="so"
    MAIN_PROGRAM="target/release/main-program"
elif [[ "$OSTYPE" == "darwin"* ]]; then
    PLUGIN_EXT="dylib"
    MAIN_PROGRAM="target/release/main-program"
elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "cygwin" ]] || [[ "$OSTYPE" == "win32" ]]; then
    PLUGIN_EXT="dll"
    MAIN_PROGRAM="target/release/main-program.exe"
else
    echo "Warning: Unknown OS type '$OSTYPE', assuming Linux..."
    PLUGIN_EXT="so"
    MAIN_PROGRAM="target/release/main-program"
fi

PLUGIN_PATH="target/release/libreverse_plugin.${PLUGIN_EXT}"

# Check if the files exist
if [[ ! -f "$MAIN_PROGRAM" ]]; then
    echo "Error: Main program not found at $MAIN_PROGRAM"
    echo "Make sure the build completed successfully."
    exit 1
fi

if [[ ! -f "$PLUGIN_PATH" ]]; then
    echo "Error: Plugin not found at $PLUGIN_PATH"
    echo "Make sure the build completed successfully."
    exit 1
fi

echo "=== Running Dynamic Plugin Loading Example ==="
echo "Main program: $MAIN_PROGRAM"
echo "Plugin: $PLUGIN_PATH"
echo

# Run the main program with the plugin
exec "$MAIN_PROGRAM" "$PLUGIN_PATH"
