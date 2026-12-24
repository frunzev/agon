import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';
import 'package:flutter/foundation.dart';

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
  Future<void> openTerminal(AgentKind agent, AgentPlace place) {
    _failedTerminal = null;
    return _terminalRepository.openTerminal(agent, place);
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

  @override
  Future<void> forgetCredential() async {
    _keepContainerCredential(null);
  }

  Future<void> finishLogin() async {
    final LoginTerminal runningTerminal = _requireRunningTerminal();
    await _terminalRepository.closeTerminal();

    if (runningTerminal.place == AgentPlace.container) {
      _keepContainerCredential(AgentCredentialKind.longLivedToken);
      return;
    }
    _markLoggedIn(runningTerminal.agent);
  }

  Future<void> failLogin(String problem) async {
    final LoginTerminal runningTerminal = _requireRunningTerminal();
    await _terminalRepository.closeTerminal();

    _failedTerminal = LoginTerminal(
      agent: runningTerminal.agent,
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
    final AgentLoginStatus? knownStatus = _status;
    if (knownStatus != null) {
      _status = AgentLoginStatus(
        claudeLogin: knownStatus.claudeLogin,
        codexLogin: knownStatus.codexLogin,
        geminiLogin: knownStatus.geminiLogin,
        containerCredential: credential,
      );
    }
    notifyListeners();
  }

  AgentLoginState _findStateAfterLogin(
    AgentLoginStatus known,
    AgentKind agent,
    AgentKind loggedIn,
  ) {
    return agent == loggedIn
        ? AgentLoginState.loggedIn
        : known.findLocalLogin(agent);
  }

  void _markLoggedIn(AgentKind loggedIn) {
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
      );
    }
    notifyListeners();
  }
}
