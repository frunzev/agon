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
    this.containerLogins = const <RunnerAgent>[],
    this.extraLogins = const <RunnerAgent>[],
    this.leftLogins = const <RunnerAgent>[],
  });

  final AgentLoginState claudeLogin;
  final AgentLoginState codexLogin;
  final AgentLoginState geminiLogin;
  final AgentCredentialKind? containerCredential;
  final List<RunnerAgent> containerLogins;
  final List<RunnerAgent> extraLogins;
  final List<RunnerAgent> leftLogins;

  AgentLoginState findLocalLogin(AgentKind agent) {
    return switch (agent) {
      AgentKind.claudeCode => claudeLogin,
      AgentKind.codex => codexLogin,
      AgentKind.geminiCli => geminiLogin,
    };
  }

  AgentLoginState findLogin(
    AgentSubscription subscription,
    AgentPlace place,
  ) {
    if (place == AgentPlace.container) {
      return _findState(containerLogins, subscription);
    }
    if (subscription.isFirst) {
      return findLocalLogin(subscription.agent);
    }
    return _findState(extraLogins, subscription);
  }

  List<RunnerAgent> listExtraLogins(AgentPlace place) {
    if (place == AgentPlace.localProcess) {
      return extraLogins;
    }
    return <RunnerAgent>[
      for (final RunnerAgent kept in containerLogins)
        if (!kept.subscription.isFirst) kept,
    ];
  }

  AgentLoginState _findState(
    List<RunnerAgent> logins,
    AgentSubscription subscription,
  ) {
    for (final RunnerAgent login in logins) {
      if (login.subscription == subscription) {
        return login.state;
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
