import 'dart:math';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../../support/random_inputs.dart';
import 'agent_login_inputs.dart';
import 'agent_login_steps.dart';

Future<CountedRepository> buildCountedRepositoryAfterRandomSteps(
  Random random,
) async {
  final CountedRepository counted = buildCountedRepository(
    randomAgentLoginStatus(random),
  );
  await runRandomLoginSteps(random, counted.repository);
  return counted;
}

Future<CountedRepository> buildCountedRepositoryWithTypedLines(
  Random random,
) async {
  final CountedRepository counted = buildCountedRepository(
    randomAgentLoginStatus(random),
  );
  await counted.repository.openTerminal(
    AgentKind.claudeCode,
    pickOne(random, AgentPlace.values),
  );
  await typeRandomLoginLines(random, counted.repository);
  return counted;
}
