use shared::{CreatePluginFn, Plugin, CREATE_PLUGIN_SYMBOL};

/// A simple example plugin that reverses strings
pub struct ReversePlugin;

impl Plugin for ReversePlugin {
    fn name(&self) -> &str {
        "Reverse Plugin"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn description(&self) -> &str {
        "A plugin that reverses the input string"
    }

    fn execute(&self, input: &str) -> String {
        format!("Reversed: {}", input.chars().rev().collect::<String>())
    }
}

/// Entry point function for creating the plugin
/// This function will be called by the main program when loading the plugin
#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(ReversePlugin)
}
