import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';

import '../../../../support/container_logins.dart';
import '../../../../support/random_inputs.dart';

const String enterKey = '\r';
const Map<AgentPlace, String> nodeLoginCommands = <AgentPlace, String>{
  AgentPlace.container: 'claude setup-token',
  AgentPlace.localProcess: 'claude auth login',
};
const List<String> _keyCharacters = <String>[
  'a',
  'Z',
  '0',
  '-',
  '_',
  '.',
  'é',
  '\u{1F511}',
];
const List<String> _paddings = <String>['', ' ', '\t', '\n', '\r\n', '\u3000'];
const int _longestKey = 24;

AgentLoginStatus randomKnownAgentLoginStatus(Random random) {
  final List<AgentCredentialKind?> credentials = <AgentCredentialKind?>[
    null,
    ...AgentCredentialKind.values,
  ];
  final AgentCredentialKind? credential = pickOne(random, credentials);
  return AgentLoginStatus(
    claudeLogin: pickOne(random, AgentLoginState.values),
    containerCredential: credential,
    containerLogins: listFirstContainerLogins(
      claude: findStateOfCredential(credential),
    ),
  );
}

Future<RemovedLogin> removeFirstClaude(AgentLoginRepository repository) {
  return repository.removeSubscription(
    const AgentSubscription(AgentKind.claudeCode),
    AgentPlace.container,
  );
}

AgentLoginStatus? randomAgentLoginStatus(Random random) {
  if (random.nextInt(4) == 0) {
    return null;
  }
  return randomKnownAgentLoginStatus(random);
}

String randomValidApiKey(Random random) {
  final StringBuffer key = StringBuffer(pickOne(random, _paddings));
  final int length = 1 + random.nextInt(_longestKey);
  for (int i = 0; i < length; i += 1) {
    key.write(pickOne(random, _keyCharacters));
  }
  key.write(pickOne(random, _paddings));
  return key.toString();
}
