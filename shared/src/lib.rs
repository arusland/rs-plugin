/// Shared trait definition for plugins
pub trait Plugin: Send + Sync {
    /// Get the name of the plugin
    fn name(&self) -> &str;

    /// Get the version of the plugin
    fn version(&self) -> &str;

    /// Execute the main functionality of the plugin
    fn execute(&self, input: &str) -> String;

    /// Get plugin description
    fn description(&self) -> &str;
}

/// Function signature for creating a plugin instance
/// This will be the entry point that the main program calls when loading the plugin
pub type CreatePluginFn = fn() -> Box<dyn Plugin>;

/// Symbol name for the plugin creation function
/// This is the symbol that will be looked up in the dynamic library
pub const CREATE_PLUGIN_SYMBOL: &str = "create_plugin";
