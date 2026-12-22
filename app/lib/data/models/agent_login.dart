import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/wire_named.dart';

enum ClaudeLogin implements WireNamed {
  loggedIn('logged_in'),
  notLoggedIn('not_logged_in'),
  notInstalled('not_installed'),
  unknown('unknown');

  ClaudeLogin(this.wireName);

  @override
  final String wireName;

  static ClaudeLogin decode(Object? json) => decodeWireName(values, json);
}

enum AgentCredentialKind implements WireNamed {
  longLivedToken('long_lived_token'),
  apiKey('api_key');

  AgentCredentialKind(this.wireName);

  @override
  final String wireName;

  static AgentCredentialKind decode(Object? json) =>
      decodeWireName(values, json);
}

enum LoginTerminalState implements WireNamed {
  running('running'),
  finished('finished'),
  failed('failed');

  LoginTerminalState(this.wireName);

  @override
  final String wireName;

  static LoginTerminalState decode(Object? json) =>
      decodeWireName(values, json);
}

final class AgentLoginStatus {
  const AgentLoginStatus({
    required this.claudeLogin,
    required this.containerCredential,
  });

  final ClaudeLogin claudeLogin;
  final AgentCredentialKind? containerCredential;
}

final class LoginTerminal {
  LoginTerminal({
    required this.place,
    required this.command,
    required List<String> lines,
    required this.state,
    required this.problem,
  }) : lines = List<String>.unmodifiable(lines);

  final AgentPlace place;
  final String command;
  final List<String> lines;
  final LoginTerminalState state;
  final String? problem;
}
