import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

RunnerAgent buildContainerLogin(
  AgentSubscription subscription,
  AgentLoginState state,
) {
  return RunnerAgent(
    agent: subscription.agent,
    subscriptionNumber: subscription.number,
    place: AgentPlace.container,
    state: state,
  );
}

List<RunnerAgent> listFirstContainerLogins({
  AgentLoginState claude = AgentLoginState.notLoggedIn,
  AgentLoginState codex = AgentLoginState.notLoggedIn,
}) {
  return <RunnerAgent>[
    buildContainerLogin(const AgentSubscription(AgentKind.claudeCode), claude),
    buildContainerLogin(const AgentSubscription(AgentKind.codex), codex),
  ];
}

AgentLoginState findStateOfCredential(AgentCredentialKind? credential) {
  return credential == null
      ? AgentLoginState.notLoggedIn
      : AgentLoginState.loggedIn;
}

List<RunnerAgent> withContainerLogin(
  List<RunnerAgent> logins,
  AgentSubscription subscription,
  AgentLoginState state,
) {
  final bool isKept =
      subscription.isFirst || state == AgentLoginState.loggedIn;
  return <RunnerAgent>[
    for (final RunnerAgent login in logins)
      if (login.subscription != subscription) login,
    if (isKept) buildContainerLogin(subscription, state),
  ];
}

AgentLoginStatus buildLoginStatus({
  required AgentLoginState claude,
  required AgentCredentialKind? credential,
}) {
  return AgentLoginStatus(
    claudeLogin: claude,
    containerCredential: credential,
    containerLogins: listFirstContainerLogins(
      claude: findStateOfCredential(credential),
    ),
  );
}
