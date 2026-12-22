import 'package:agent_orchestration/bridge/codecs/agent_login_values.dart'
    as node;
import 'package:agent_orchestration/data/models/agent_login.dart';

AgentLoginStatus mapAgentLoginStatusFromNode(node.AgentLoginStatusView view) {
  return AgentLoginStatus(
    claudeLogin: view.claudeLogin,
    containerCredential: view.containerCredential,
  );
}

LoginTerminal mapLoginTerminalFromNode(node.AgentLoginView view) {
  return LoginTerminal(
    place: view.place,
    command: view.command,
    lines: view.lines,
    state: view.state,
    problem: view.problem,
  );
}
