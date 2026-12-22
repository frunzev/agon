import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/data/models/agent_login.dart'
    show AgentCredentialKind, ClaudeLogin, LoginTerminalState;

export 'package:agent_orchestration/data/models/agent_login.dart'
    show AgentCredentialKind, ClaudeLogin, LoginTerminalState;

final class AgentLoginStatusView implements JsonEncodable {
  const AgentLoginStatusView({
    required this.claudeLogin,
    required this.containerCredential,
  });

  factory AgentLoginStatusView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgentLoginStatusView(
      claudeLogin: readField(fields, 'claude_login', ClaudeLogin.decode),
      containerCredential: readOptionalField(
        fields,
        'container_credential',
        AgentCredentialKind.decode,
      ),
    );
  }

  final ClaudeLogin claudeLogin;
  final AgentCredentialKind? containerCredential;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'claude_login': claudeLogin.wireName,
      'container_credential': containerCredential?.wireName,
    };
  }
}

final class AgentLoginView implements JsonEncodable {
  AgentLoginView({
    required this.place,
    required this.command,
    required List<String> lines,
    required this.state,
    required this.problem,
  }) : lines = List<String>.unmodifiable(lines);

  factory AgentLoginView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgentLoginView(
      place: readField(fields, 'place', AgentPlace.decode),
      command: readField(fields, 'command', decodeText),
      lines: readListField(fields, 'lines', decodeText),
      state: readField(fields, 'state', LoginTerminalState.decode),
      problem: readOptionalField(fields, 'problem', decodeText),
    );
  }

  final AgentPlace place;
  final String command;
  final List<String> lines;
  final LoginTerminalState state;
  final String? problem;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'place': place.wireName,
      'command': command,
      'lines': lines,
      'state': state.wireName,
      'problem': problem,
    };
  }
}

AgentLoginView? decodeOptionalAgentLogin(Object? json) {
  if (json == null) {
    return null;
  }
  return AgentLoginView.fromJson(json);
}
