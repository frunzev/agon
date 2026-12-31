import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';

const String loggedInText = 'Logged in';
const String notLoggedInText = 'Not logged in';
const String notInstalledText = 'Not installed';
const String unknownLoginText = 'Unknown';
const String connectedText = 'Connected';
const String connectedWithApiKeyText = 'Connected with an API key';
const String notConnectedText = 'Not connected';
const String logInLabel = 'Log in';
const String connectClaudeCodeLabel = 'Connect Claude Code';
const String useApiKeyLabel = 'Use an API key instead';
const String disconnectLabel = 'Disconnect';
const String sendLabel = 'Send';
const String closeLabel = 'Close';
const String saveKeyLabel = 'Save key';
const String cancelLabel = 'Cancel';
const String apiKeyFieldLabel = 'Anthropic API key';
const String apiKeyHint =
    'Each container gets it as ANTHROPIC_API_KEY. It stays in the sandbox.';
const String terminalPlaceholder = 'Type here, then press Enter';
const String commandPrompt = r'$ ';
const String thisComputerLoginHint =
    "Claude Code couldn't log in for this run. Connect it on this "
    "computer's runner page.";
const List<String> _loginProblemMarks = <String>[
  'Not logged in',
  'Please run /login',
];

enum AgentLoginAction { logIn, connect, useApiKey, disconnect }

final class AgentLoginDescription {
  const AgentLoginDescription({
    required this.statusText,
    required this.detail,
    required this.isReady,
  });

  final String statusText;
  final String detail;
  final bool isReady;
}

String describeConnectLabel(AgentKind agent) => 'Connect ${agent.label}';

AgentLoginDescription describeAgentLogin({
  required AgentSubscription subscription,
  required AgentPlace place,
  required AgentLoginStatus status,
}) {
  final AgentLoginState login = status.findLogin(subscription, place);
  return switch (place) {
    AgentPlace.localProcess => _describeLocalLogin(subscription, login),
    AgentPlace.container => _describeContainerLogin(
      subscription,
      login,
      credential: _isMainClaude(subscription)
          ? status.containerCredential
          : null,
    ),
  };
}

bool _isMainClaude(AgentSubscription subscription) {
  return subscription.isFirst && subscription.agent == AgentKind.claudeCode;
}

List<AgentLoginAction> chooseAgentLoginActions({
  required AgentSubscription subscription,
  required AgentPlace place,
  required AgentLoginStatus status,
}) {
  final AgentLoginState login = status.findLogin(subscription, place);
  if (place == AgentPlace.localProcess) {
    return <AgentLoginAction>[
      if (login == AgentLoginState.notLoggedIn) AgentLoginAction.logIn,
    ];
  }

  if (login == AgentLoginState.loggedIn) {
    return const <AgentLoginAction>[AgentLoginAction.disconnect];
  }
  return <AgentLoginAction>[
    AgentLoginAction.connect,
    if (_isMainClaude(subscription)) AgentLoginAction.useApiKey,
  ];
}

String describeAgentLoginTitle({
  required AgentSubscription subscription,
  required AgentPlace place,
}) {
  return switch (place) {
    AgentPlace.container => '${subscription.label} in Docker',
    AgentPlace.localProcess => '${subscription.label} on this computer',
  };
}

String describeTerminalLabel(AgentSubscription subscription) {
  return '${subscription.label} login';
}

String describeTerminalHint(AgentKind agent) {
  return 'Finish in your browser. Paste the code here if ${agent.label} asks '
      'for it.';
}

String describeAgentLoginAction(AgentLoginAction action, AgentKind agent) {
  return switch (action) {
    AgentLoginAction.logIn => logInLabel,
    AgentLoginAction.connect => describeConnectLabel(agent),
    AgentLoginAction.useApiKey => useApiKeyLabel,
    AgentLoginAction.disconnect => disconnectLabel,
  };
}

bool isAgentLoginProblem(String reason) {
  for (final String mark in _loginProblemMarks) {
    if (reason.contains(mark)) {
      return true;
    }
  }
  return false;
}

String describeOtherRunnerLoginHint(String runnerName) {
  return 'Claude Code is not connected on $runnerName. Connect it in the '
      'app on that computer, on its runner page.';
}

AgentLoginDescription _describeLocalLogin(
  AgentSubscription subscription,
  AgentLoginState login,
) {
  final String subscriptionName = subscription.label;
  return switch (login) {
    AgentLoginState.loggedIn => AgentLoginDescription(
      statusText: loggedInText,
      detail: 'Agents here use your $subscriptionName login.',
      isReady: true,
    ),
    AgentLoginState.notLoggedIn => AgentLoginDescription(
      statusText: notLoggedInText,
      detail:
          'Agents here use your $subscriptionName login. Log in once and '
          'every run uses it.',
      isReady: false,
    ),
    AgentLoginState.notInstalled => AgentLoginDescription(
      statusText: notInstalledText,
      detail:
          'Install ${subscription.agent.label} on this computer, then open '
          'this page again.',
      isReady: false,
    ),
    AgentLoginState.unknown => AgentLoginDescription(
      statusText: unknownLoginText,
      detail:
          "$subscriptionName didn't say whether it is logged in. Open this "
          'page again to check.',
      isReady: false,
    ),
  };
}

AgentLoginDescription _describeContainerLogin(
  AgentSubscription subscription,
  AgentLoginState login, {
  required AgentCredentialKind? credential,
}) {
  final String subscriptionName = subscription.label;
  if (login == AgentLoginState.unknown) {
    return const AgentLoginDescription(
      statusText: unknownLoginText,
      detail:
          'The sandbox did not say which logins it keeps. Open this page '
          'again to check.',
      isReady: false,
    );
  }
  if (login != AgentLoginState.loggedIn) {
    return AgentLoginDescription(
      statusText: notConnectedText,
      detail:
          'Connect $subscriptionName once for the agents in Docker. '
          '$loginStaysInSandboxText',
      isReady: false,
    );
  }
  if (credential == AgentCredentialKind.apiKey) {
    return const AgentLoginDescription(
      statusText: connectedWithApiKeyText,
      detail:
          'Only the containers of its tasks get your API key. '
          '$loginStaysInSandboxText',
      isReady: true,
    );
  }
  return AgentLoginDescription(
    statusText: connectedText,
    detail:
        'Only the containers of its tasks get your $subscriptionName login. '
        '$loginStaysInSandboxText',
    isReady: true,
  );
}
