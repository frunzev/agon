import 'dart:math';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../../support/random_inputs.dart';
import 'agent_login_inputs.dart';

Future<FakeAgentLoginRepository> buildLoginMaybeInTerminal(
  Random random,
) async {
  final FakeAgentLoginRepository repository = FakeAgentLoginRepository(
    status: randomAgentLoginStatus(random),
  );
  if (random.nextBool()) {
    await repository.openTerminal(
      AgentKind.claudeCode,
      pickOne(random, AgentPlace.values),
    );
  }
  return repository;
}

Future<FakeAgentLoginRepository> buildLoginInTerminal(Random random) async {
  final FakeAgentLoginRepository repository = FakeAgentLoginRepository(
    status: randomAgentLoginStatus(random),
  );
  await repository.openTerminal(
    AgentKind.claudeCode,
    pickOne(random, AgentPlace.values),
  );
  return repository;
}
