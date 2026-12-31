import 'package:agent_orchestration/shared/bridge/codecs/agent_login_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/agent_login.dart';

AgentLoginStatus mapAgentLoginStatusFromNode(node.AgentLoginStatusView view) {
  return AgentLoginStatus(
    claudeLogin: view.claudeLogin,
    codexLogin: view.codexLogin,
    geminiLogin: view.geminiLogin,
    containerCredential: view.containerCredential,
    containerLogins: view.containerLogins,
    extraLogins: view.extraLogins,
    leftLogins: view.leftLogins,
  );
}

LoginTerminal mapLoginTerminalFromNode(node.AgentLoginView view) {
  return LoginTerminal(
    agent: view.agent,
    subscriptionNumber: view.subscriptionNumber,
    place: view.place,
    command: view.command,
    lines: view.lines,
    state: view.state,
    problem: view.problem,
  );
}
