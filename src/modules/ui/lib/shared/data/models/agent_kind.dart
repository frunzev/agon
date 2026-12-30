import 'package:agent_orchestration/shared/data/models/wire_named.dart';

const List<AgentKind> offeredAgents = <AgentKind>[
  AgentKind.claudeCode,
  AgentKind.codex,
];

enum AgentKind implements WireNamed {
  claudeCode('claude_code', 'Claude Code'),
  codex('codex', 'Codex'),
  geminiCli('gemini_cli', 'Gemini CLI');

  AgentKind(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static AgentKind decode(Object? json) => decodeWireName(values, json);
}
