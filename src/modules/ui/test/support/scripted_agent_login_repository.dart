import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:flutter/foundation.dart';

import 'container_logins.dart';
import 'fakes.dart';

const String _noRunningLoginProblem = 'no login terminal is running';

final class ScriptedAgentLoginRepository extends ChangeNotifier
    implements AgentLoginRepository {
  ScriptedAgentLoginRepository({required AgentLoginStatus? status})
    : _status = status {
    _terminalRepository.addListener(notifyListeners);
  }

  final FakeAgentLoginRepository _terminalRepository =
      FakeAgentLoginRepository(status: null);
  AgentLoginStatus? _status;
  LoginTerminal? _failedTerminal;
  RemovedLogin removedLogin = RemovedLogin.ended;

  @override
  AgentLoginStatus? findStatus() => _status;

  @override
  LoginTerminal? findTerminal() {
    return _failedTerminal ?? _terminalRepository.findTerminal();
  }

  @override
  Future<void> checkStatus() async {
    notifyListeners();
  }

  @override
  Future<void> openTerminal(
    AgentKind agent,
    AgentPlace place, {
    int subscriptionNumber = firstSubscriptionNumber,
  }) {
    _failedTerminal = null;
    return _terminalRepository.openTerminal(
      agent,
      place,
      subscriptionNumber: subscriptionNumber,
    );
  }

  @override
  Future<RemovedLogin> removeSubscription(
    AgentSubscription subscription,
    AgentPlace place,
  ) async {
    _status = withoutSubscription(_status, subscription, place);
    notifyListeners();
    return removedLogin;
  }

  @override
  Future<void> typeIntoTerminal(String keys) {
    return _terminalRepository.typeIntoTerminal(keys);
  }

  @override
  Future<void> closeTerminal() {
    _failedTerminal = null;
    return _terminalRepository.closeTerminal();
  }

  @override
  Future<void> saveApiKey(String apiKey) async {
    await _terminalRepository.saveApiKey(apiKey);
    _keepContainerCredential(AgentCredentialKind.apiKey);
  }

  Future<void> finishLogin() async {
    final LoginTerminal runningTerminal = _requireRunningTerminal();
    await _terminalRepository.closeTerminal();

    if (runningTerminal.place == AgentPlace.container) {
      _keepContainerLogin(runningTerminal.subscription);
      return;
    }
    _markLoggedIn(runningTerminal.subscription);
  }

  Future<void> failLogin(String problem) async {
    final LoginTerminal runningTerminal = _requireRunningTerminal();
    await _terminalRepository.closeTerminal();

    _failedTerminal = LoginTerminal(
      agent: runningTerminal.agent,
      subscriptionNumber: runningTerminal.subscriptionNumber,
      place: runningTerminal.place,
      command: runningTerminal.command,
      lines: runningTerminal.lines,
      state: LoginTerminalState.failed,
      problem: problem,
    );
    notifyListeners();
  }

  LoginTerminal _requireRunningTerminal() {
    final LoginTerminal? runningTerminal = _terminalRepository.findTerminal();
    if (runningTerminal == null) {
      throw StateError(_noRunningLoginProblem);
    }
    return runningTerminal;
  }

  void _keepContainerCredential(AgentCredentialKind? credential) {
    _status = withContainerCredential(_status, credential);
    notifyListeners();
  }

  void _keepContainerLogin(AgentSubscription loggedIn) {
    if (loggedIn == const AgentSubscription(AgentKind.claudeCode)) {
      _keepContainerCredential(AgentCredentialKind.longLivedToken);
      return;
    }
    final AgentLoginStatus? known = _status;
    if (known != null) {
      _status = AgentLoginStatus(
        claudeLogin: known.claudeLogin,
        codexLogin: known.codexLogin,
        geminiLogin: known.geminiLogin,
        containerCredential: known.containerCredential,
        containerLogins: withContainerLogin(
          known.containerLogins,
          loggedIn,
          AgentLoginState.loggedIn,
        ),
        extraLogins: known.extraLogins,
        leftLogins: known.leftLogins,
      );
    }
    notifyListeners();
  }

  AgentLoginState _findStateAfterLogin(
    AgentLoginStatus known,
    AgentKind agent,
    AgentSubscription loggedIn,
  ) {
    return AgentSubscription(agent) == loggedIn
        ? AgentLoginState.loggedIn
        : known.findLocalLogin(agent);
  }

  void _markLoggedIn(AgentSubscription loggedIn) {
    final AgentLoginStatus? knownStatus = _status;
    if (knownStatus != null) {
      _status = AgentLoginStatus(
        claudeLogin: _findStateAfterLogin(
          knownStatus,
          AgentKind.claudeCode,
          loggedIn,
        ),
        codexLogin: _findStateAfterLogin(
          knownStatus,
          AgentKind.codex,
          loggedIn,
        ),
        geminiLogin: _findStateAfterLogin(
          knownStatus,
          AgentKind.geminiCli,
          loggedIn,
        ),
        containerCredential: knownStatus.containerCredential,
        containerLogins: knownStatus.containerLogins,
        leftLogins: knownStatus.leftLogins,
        extraLogins: <RunnerAgent>[
          for (final RunnerAgent extra in knownStatus.extraLogins)
            if (extra.subscription != loggedIn) extra,
          if (!loggedIn.isFirst)
            RunnerAgent(
              agent: loggedIn.agent,
              subscriptionNumber: loggedIn.number,
              place: AgentPlace.localProcess,
              state: AgentLoginState.loggedIn,
            ),
        ],
      );
    }
    notifyListeners();
  }
}
