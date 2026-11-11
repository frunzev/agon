#[allow(dead_code)]
#[path = "../agent_reading/mod.rs"]
mod agent_reading;
#[allow(dead_code)]
#[path = "../claude_lines/mod.rs"]
mod claude_lines;
#[allow(dead_code)]
#[path = "../claude_tool_results/mod.rs"]
mod claude_tool_results;
#[allow(dead_code)]
#[path = "../agent_streams/codex_lines.rs"]
mod codex_lines;
#[allow(dead_code)]
#[path = "../json_texts/mod.rs"]
mod json_texts;
#[allow(dead_code)]
#[path = "../agent_streams/stream_support.rs"]
mod stream_support;
#[allow(dead_code)]
mod tool_detail_support;

mod claude_file_change_properties;
mod claude_tool_call_properties;
mod claude_tool_output_properties;
mod codex_tool_answer_properties;
mod codex_tool_call_properties;
mod gemini_tool_detail_properties;
mod speech_log_properties;
mod task_folder_path_properties;
mod tool_detail_log_properties;
