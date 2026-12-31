import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter/foundation.dart';

import '../container_logins.dart';

const String _openLoginProblem = 'a login is already open';
const String _noLoginProblem = 'no login is open';
const String _blankKeyProblem =
    'the Claude Code token or API key cannot be '
    'empty';
const String _brokenKeyProblem =
    'the token or API key cannot have spaces or '
    'line breaks';
const String _loginPrompt = 'Paste code here if prompted >';
const String _enterKey = '\r';
final RegExp _surroundingWhitespace = RegExp(
  r'^\p{White_Space}+|\p{White_Space}+$',
  unicode: true,
);
final RegExp _breakingCharacters = RegExp(
  r'[\p{White_Space}\p{Cc}]',
  unicode: true,
);

final class FakeAgentLoginRepository extends ChangeNotifier
    implements AgentLoginRepository {
  FakeAgentLoginRepository({required AgentLoginStatus? status})
    : _status = status;

  AgentLoginStatus? _status;
  LoginTerminal? _terminal;

  @override
  AgentLoginStatus? findStatus() => _status;

  @override
  LoginTerminal? findTerminal() => _terminal;

  @override
  Future<void> checkStatus() async {
    notifyListeners();
  }

  @override
  Future<void> openTerminal(
    AgentKind agent,
    AgentPlace place, {
    int subscriptionNumber = firstSubscriptionNumber,
  }) async {
    if (_terminal != null) {
      throw PeopleFacingRefusal(_openLoginProblem);
    }

    _terminal = LoginTerminal(
      agent: agent,
      subscriptionNumber: subscriptionNumber,
      place: place,
      command: _describeLoginCommand(agent, place),
      lines: const <String>[_loginPrompt],
      state: LoginTerminalState.running,
      problem: null,
    );
    notifyListeners();
  }

  @override
  Future<void> typeIntoTerminal(String keys) async {
    final LoginTerminal? terminal = _terminal;
    if (terminal == null) {
      throw PeopleFacingRefusal(_noLoginProblem);
    }

    _terminal = LoginTerminal(
      agent: terminal.agent,
      subscriptionNumber: terminal.subscriptionNumber,
      place: terminal.place,
      command: terminal.command,
      lines: <String>[...terminal.lines, ..._splitTypedLines(keys)],
      state: terminal.state,
      problem: terminal.problem,
    );
    notifyListeners();
  }

  @override
  Future<void> closeTerminal() async {
    _terminal = null;
    notifyListeners();
  }

  @override
  Future<void> saveApiKey(String apiKey) async {
    final String trimmed = apiKey.replaceAll(_surroundingWhitespace, '');
    if (trimmed.isEmpty) {
      throw PeopleFacingRefusal(_blankKeyProblem);
    }
    if (_breakingCharacters.hasMatch(trimmed)) {
      throw PeopleFacingRefusal(_brokenKeyProblem);
    }

    _keepContainerCredential(AgentCredentialKind.apiKey);
  }

  @override
  Future<RemovedLogin> removeSubscription(
    AgentSubscription subscription,
    AgentPlace place,
  ) async {
    _status = withoutSubscription(_status, subscription, place);
    notifyListeners();
    return RemovedLogin.ended;
  }

  void _keepContainerCredential(AgentCredentialKind? credential) {
    _status = withContainerCredential(_status, credential);
    notifyListeners();
  }
}

AgentLoginStatus? withContainerCredential(
  AgentLoginStatus? status,
  AgentCredentialKind? credential,
) {
  if (status == null) {
    return null;
  }
  return AgentLoginStatus(
    claudeLogin: status.claudeLogin,
    codexLogin: status.codexLogin,
    geminiLogin: status.geminiLogin,
    containerCredential: credential,
    containerLogins: withContainerLogin(
      status.containerLogins,
      const AgentSubscription(AgentKind.claudeCode),
      findStateOfCredential(credential),
    ),
    extraLogins: status.extraLogins,
    leftLogins: status.leftLogins,
  );
}

AgentLoginStatus? _withoutContainerLogin(
  AgentLoginStatus status,
  AgentSubscription removed,
) {
  if (removed == const AgentSubscription(AgentKind.claudeCode)) {
    return withContainerCredential(status, null);
  }
  return AgentLoginStatus(
    claudeLogin: status.claudeLogin,
    codexLogin: status.codexLogin,
    geminiLogin: status.geminiLogin,
    containerCredential: status.containerCredential,
    containerLogins: withContainerLogin(
      status.containerLogins,
      removed,
      AgentLoginState.notLoggedIn,
    ),
    extraLogins: status.extraLogins,
    leftLogins: status.leftLogins,
  );
}

AgentLoginState _loginAfterRemoval(
  AgentLoginStatus status,
  AgentSubscription removed,
  AgentKind agent,
) {
  if (removed == AgentSubscription(agent)) {
    return AgentLoginState.notLoggedIn;
  }
  return status.findLocalLogin(agent);
}

AgentLoginStatus? withoutSubscription(
  AgentLoginStatus? status,
  AgentSubscription removed,
  AgentPlace place,
) {
  if (status == null) {
    return null;
  }
  if (place == AgentPlace.container) {
    return _withoutContainerLogin(status, removed);
  }
  return AgentLoginStatus(
    claudeLogin: _loginAfterRemoval(status, removed, AgentKind.claudeCode),
    codexLogin: _loginAfterRemoval(status, removed, AgentKind.codex),
    geminiLogin: _loginAfterRemoval(status, removed, AgentKind.geminiCli),
    containerCredential: status.containerCredential,
    containerLogins: status.containerLogins,
    extraLogins: <RunnerAgent>[
      for (final RunnerAgent extra in status.extraLogins)
        if (extra.subscription != removed) extra,
    ],
    leftLogins: <RunnerAgent>[
      for (final RunnerAgent left in status.leftLogins)
        if (left.subscription != removed) left,
    ],
  );
}

List<String> _splitTypedLines(String keys) {
  final List<String> typedLines = keys.split(_enterKey);
  if (keys.endsWith(_enterKey)) {
    typedLines.removeLast();
  }
  return typedLines;
}

String _describeLoginCommand(AgentKind agent, AgentPlace place) {
  return switch ((agent, place)) {
    (AgentKind.claudeCode, AgentPlace.container) => 'claude setup-token',
    (AgentKind.claudeCode, AgentPlace.localProcess) => 'claude auth login',
    (AgentKind.codex, AgentPlace.localProcess) => 'codex login',
    (AgentKind.geminiCli, AgentPlace.localProcess) => 'gemini',
    (AgentKind.codex, AgentPlace.container) => 'codex login --device-auth',
    (AgentKind.geminiCli, AgentPlace.container) => throw PeopleFacingRefusal(
      '${agent.label} can log in only on this computer',
    ),
  };
}
