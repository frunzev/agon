import 'package:agent_orchestration/shared/bridge/codecs/agent_subscription_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/runner_agent_values.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart'
    show AgentCredentialKind, AgentKind, AgentLoginState, LoginTerminalState;
import 'package:agent_orchestration/shared/data/models/runner_agent.dart';

export 'package:agent_orchestration/shared/data/models/agent_login.dart'
    show AgentCredentialKind, AgentKind, AgentLoginState, LoginTerminalState;

final class AgentLoginStatusView implements JsonEncodable {
  const AgentLoginStatusView({
    required this.claudeLogin,
    required this.codexLogin,
    required this.geminiLogin,
    required this.containerCredential,
    this.containerLogins = const <RunnerAgent>[],
    this.extraLogins = const <RunnerAgent>[],
    this.leftLogins = const <RunnerAgent>[],
  });

  factory AgentLoginStatusView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgentLoginStatusView(
      claudeLogin: readField(fields, 'claude_login', AgentLoginState.decode),
      codexLogin: readField(fields, 'codex_login', AgentLoginState.decode),
      geminiLogin: readField(fields, 'gemini_login', AgentLoginState.decode),
      containerCredential: readOptionalField(
        fields,
        'container_credential',
        AgentCredentialKind.decode,
      ),
      containerLogins: readListField(
        fields,
        'container_logins',
        decodeRunnerAgent,
      ),
      extraLogins: readListField(fields, 'extra_logins', decodeRunnerAgent),
      leftLogins: readListField(fields, 'left_logins', decodeRunnerAgent),
    );
  }

  final AgentLoginState claudeLogin;
  final AgentLoginState codexLogin;
  final AgentLoginState geminiLogin;
  final AgentCredentialKind? containerCredential;
  final List<RunnerAgent> containerLogins;
  final List<RunnerAgent> extraLogins;
  final List<RunnerAgent> leftLogins;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'claude_login': claudeLogin.wireName,
      'codex_login': codexLogin.wireName,
      'gemini_login': geminiLogin.wireName,
      'container_credential': containerCredential?.wireName,
      'container_logins': encodeEach(containerLogins, encodeRunnerAgent),
      'extra_logins': encodeEach(extraLogins, encodeRunnerAgent),
      'left_logins': encodeEach(leftLogins, encodeRunnerAgent),
    };
  }
}

final class AgentLoginView implements JsonEncodable {
  AgentLoginView({
    required this.agent,
    required this.subscriptionNumber,
    required this.place,
    required this.command,
    required List<String> lines,
    required this.state,
    required this.problem,
  }) : lines = List<String>.unmodifiable(lines);

  factory AgentLoginView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgentLoginView(
      agent: readField(fields, 'agent', AgentKind.decode),
      subscriptionNumber: readSubscriptionNumber(fields),
      place: readField(fields, 'place', AgentPlace.decode),
      command: readField(fields, 'command', decodeText),
      lines: readListField(fields, 'lines', decodeText),
      state: readField(fields, 'state', LoginTerminalState.decode),
      problem: readOptionalField(fields, 'problem', decodeText),
    );
  }

  final AgentKind agent;
  final int subscriptionNumber;
  final AgentPlace place;
  final String command;
  final List<String> lines;
  final LoginTerminalState state;
  final String? problem;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'agent': agent.wireName,
      ...writeSubscriptionNumber(subscriptionNumber),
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
