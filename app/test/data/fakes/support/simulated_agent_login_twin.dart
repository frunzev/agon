import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/node_backed.dart';

import '../../node_backed/support/simulated_agent_login_node.dart';
import '../../node_backed/support/simulated_node_replies.dart';

const Duration _pollInterval = Duration(milliseconds: 1);
const Map<AgentLoginState, String> _nodeClaudeLogins =
    <AgentLoginState, String>{
      AgentLoginState.loggedIn: 'logged_in',
      AgentLoginState.notLoggedIn: 'not_logged_in',
      AgentLoginState.notInstalled: 'not_installed',
      AgentLoginState.unknown: 'unknown',
    };
const Map<AgentCredentialKind, String> _nodeCredentials =
    <AgentCredentialKind, String>{
      AgentCredentialKind.longLivedToken: 'long_lived_token',
      AgentCredentialKind.apiKey: 'api_key',
    };

typedef CheckedAgentLoginNode = ({
  SimulatedAgentLoginNode node,
  NodeBackedAgentLoginRepository nodeBacked,
});

Future<CheckedAgentLoginNode> openCheckedAgentLoginNode(
  AgentLoginStatus status,
) async {
  final SimulatedAgentLoginNode simulated = SimulatedAgentLoginNode();
  simulated.claudeLogin = _nodeClaudeLogins[status.claudeLogin]!;
  simulated.containerCredential = _nodeCredentials[status.containerCredential];
  final NodeBackedAgentLoginRepository nodeBacked =
      NodeBackedAgentLoginRepository(
        channel: buildSimulatedChannel(simulated.answer),
        pollInterval: _pollInterval,
      );
  await nodeBacked.checkStatus();
  return (node: simulated, nodeBacked: nodeBacked);
}
