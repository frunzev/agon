import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner_agent.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';

export 'package:agent_orchestration/shared/data/models/agent_kind.dart';
export 'package:agent_orchestration/shared/data/models/runner_agent.dart'
    show AgentLoginState;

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

enum RemovedLogin implements WireNamed {
  ended('ended'),
  mayStayValid('may_stay_valid');

  RemovedLogin(this.wireName);

  @override
  final String wireName;

  static RemovedLogin decode(Object? json) => decodeWireName(values, json);
}

final class AgentLoginStatus {
  const AgentLoginStatus({
    required this.claudeLogin,
    required this.containerCredential,
    this.codexLogin = AgentLoginState.unknown,
    this.geminiLogin = AgentLoginState.unknown,
    this.extraLogins = const <RunnerAgent>[],
  });

  final AgentLoginState claudeLogin;
  final AgentLoginState codexLogin;
  final AgentLoginState geminiLogin;
  final AgentCredentialKind? containerCredential;
  final List<RunnerAgent> extraLogins;

  AgentLoginState findLocalLogin(AgentKind agent) {
    return switch (agent) {
      AgentKind.claudeCode => claudeLogin,
      AgentKind.codex => codexLogin,
      AgentKind.geminiCli => geminiLogin,
    };
  }

  AgentLoginState findLogin(AgentSubscription subscription) {
    if (subscription.isFirst) {
      return findLocalLogin(subscription.agent);
    }

    for (final RunnerAgent extra in extraLogins) {
      if (extra.subscription == subscription) {
        return extra.state;
      }
    }
    return AgentLoginState.unknown;
  }
}

final class LoginTerminal {
  LoginTerminal({
    required this.agent,
    required this.place,
    required this.command,
    required List<String> lines,
    required this.state,
    required this.problem,
    this.subscriptionNumber = firstSubscriptionNumber,
  }) : lines = List<String>.unmodifiable(lines);

  final AgentKind agent;
  final int subscriptionNumber;
  final AgentPlace place;
  final String command;
  final List<String> lines;
  final LoginTerminalState state;
  final String? problem;

  AgentSubscription get subscription {
    return AgentSubscription(agent, subscriptionNumber);
  }
}
