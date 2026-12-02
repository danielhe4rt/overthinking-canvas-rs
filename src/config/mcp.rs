use laravel::config::Section;

/// How the agent reaches the canvases.
#[derive(Debug, Clone, Section)]
pub struct Mcp {
    /// The agent runs on this machine: tools read and write file paths, and a request without a
    /// token speaks for `MCP_LOCAL_TEAM`. Turn it off on a server, where every request needs a
    /// token and files travel inline.
    #[env("MCP_LOCAL_FILES", default = true)]
    pub local_files: bool,
    /// The team slug a local agent without a token works in. Without it, the oldest team.
    #[env("MCP_LOCAL_TEAM")]
    pub local_team: Option<String>,
}
