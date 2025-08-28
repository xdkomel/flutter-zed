use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use zed_extension_api::{
    self as zed,
    serde_json,
    DebugConfig, DebugScenario, DebugTaskDefinition, DebugAdapterBinary, StartDebuggingRequestArgumentsRequest,
    Result,
};

#[derive(Default)]
struct FlutterExtension {}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlutterDebugConfig {
    #[serde(default)]
    args: Vec<String>,
    request: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cwd: Option<String>,
    #[serde(default)]
    env: HashMap<String, String>,
}

impl FlutterExtension {
    const ADAPTER_NAME: &str = "Flutter";
}

impl zed::Extension for FlutterExtension {
    fn new() -> Self {
        Self::default()
    }

    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        worktree: &zed::Worktree,
    ) -> Result<DebugAdapterBinary, String> {
        if adapter_name != Self::ADAPTER_NAME {
            return Err(format!("Cannot create binary for adapter: {adapter_name}"));
        }

        let configuration = config.config.to_string();
        let config: FlutterDebugConfig =
            serde_json::from_str(&config.config).map_err(|e| e.to_string())?;
        let request = match config.request.as_str() {
            "launch" => StartDebuggingRequestArgumentsRequest::Launch,
            "attach" => StartDebuggingRequestArgumentsRequest::Attach,
            other => return Err(format!("Unexpected value for `request` key in Swift debug adapter configuration: {other:?}"))
        };

        // Build command/arguments:
        // prefer user-provided path; otherwise locate `flutter`
        let (command, arguments) = if let Some(path) = user_provided_debug_adapter_path {
            // if user provided the path, treat it as the full command (no extra args by default)
            (path, Vec::<String>::new())
        } else {
            // find flutter in PATH
            let flutter = worktree
                .which("flutter")
                .ok_or_else(|| "Could not find `flutter` in PATH".to_owned())?;
            let args = vec!["debug_adapter".to_string()];
            (flutter, args)
        };

        let envs: Vec<(String, String)> = config.env.into_iter().collect();

        let cwd = Some(config.cwd.unwrap_or_else(|| worktree.root_path()));

        Ok(DebugAdapterBinary {
            command: Some(command),
            arguments,
            envs,
            cwd,
            connection: None,
            request_args: zed::StartDebuggingRequestArguments {
                configuration,
                request,
            },
        })
    }

    fn dap_request_kind(
        &mut self,
        adapter_name: String,
        config: serde_json::Value,
    ) -> Result<StartDebuggingRequestArgumentsRequest, String> {
        if adapter_name != Self::ADAPTER_NAME {
            return Err(format!("Cannot handle adapter: {}", adapter_name));
        }

        match config.get("request") {
            Some(v) if v == "launch" => Ok(StartDebuggingRequestArgumentsRequest::Launch),
            Some(v) if v == "attach" => Ok(StartDebuggingRequestArgumentsRequest::Attach),
            Some(value) => Err(format!(
                "Unexpected value for `request` key in Flutter debug adapter configuration: {value:?}"
            )),
            None => Err("Missing required `request` field in Flutter debug adapter configuration".into()),
        }
    }

    fn dap_config_to_scenario(
        &mut self,
        zed_scenario: DebugConfig,
    ) -> Result<DebugScenario, String> {
        match zed_scenario.request {
            zed::DebugRequest::Launch(launch) => {
                // Map generic launch -> Flutter debug config JSON
                let config_obj = FlutterDebugConfig {
                    args: launch.args,
                    env: launch.envs.into_iter().collect(),
                    request: "launch".to_string(),
                    cwd: launch.cwd.clone(),
                };

                let config_json = serde_json::to_string(&config_obj)
                    .map_err(|e| format!("Failed to serialize flutter launch config: {}", e))?;

                Ok(DebugScenario {
                    adapter: zed_scenario.adapter,
                    label: zed_scenario.label,
                    config: config_json,
                    tcp_connection: None,
                    build: None,
                })
            }
            zed::DebugRequest::Attach(_attach) => {
                // For attach, we produce a config without vmServiceUri/vmServiceInfoFile by default,
                // allowing flutter to try automatic discovery. If there is a specific field in `_attach`
                // you want mapped to `vmServiceUri` or `vmServiceInfoFile`, adapt here.
                // We preserve envs & cwd if provided in the scenario.
                let config_obj = FlutterDebugConfig {
                    request: "attach".to_string(),
                    env: HashMap::new(),
                    args: Vec::new(),
                    cwd: None,
                };

                let config_json = serde_json::to_string(&config_obj)
                    .map_err(|e| format!("Failed to serialize flutter attach config: {}", e))?;

                Ok(DebugScenario {
                    adapter: zed_scenario.adapter,
                    label: zed_scenario.label,
                    config: config_json,
                    tcp_connection: None,
                    build: None,
                })
            }
        }
    }

    // Optional: locators. If you want, implement dap_locator_create_scenario and run_dap_locator
    // to transform tasks (e.g., `flutter run` task) into debug scenarios. For now, we don't provide locators.
}

zed::register_extension!(FlutterExtension);
