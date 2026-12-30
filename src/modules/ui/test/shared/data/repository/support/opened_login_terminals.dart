import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'agent_login_contract_rigs.dart';

typedef OpenedLoginTerminals = ({
  List<NamedAgentLoginRepository> implementations,
  AgentPlace place,
});

Future<OpenedLoginTerminals> openTerminalOnEach(Random random) async {
  final List<NamedAgentLoginRepository> implementations =
      await buildRandomAgentLoginRepositories(random);
  final AgentPlace place = pickOne(random, AgentPlace.values);
  for (final NamedAgentLoginRepository implementation in implementations) {
    await implementation.repository.openTerminal(AgentKind.claudeCode, place);
  }
  return (implementations: implementations, place: place);
}

Future<void> openTerminalAtRandomPlace(
  Random random,
  NamedAgentLoginRepository implementation,
) {
  return implementation.repository.openTerminal(
    AgentKind.claudeCode,
    pickOne(random, AgentPlace.values),
  );
}

void expectTerminalOpenFor(
  NamedAgentLoginRepository implementation,
  AgentPlace place,
) {
  expect(
    projectTerminal(implementation.repository.findTerminal()),
    describeOpenTerminal(place),
    reason: implementation.name,
  );
}

typedef TwoPlaceLoginTerminals = ({
  List<NamedAgentLoginRepository> implementations,
  AgentPlace firstPlace,
  AgentPlace secondPlace,
});

Future<TwoPlaceLoginTerminals> openFirstOfTwoPlaces(Random random) async {
  final OpenedLoginTerminals opened = await openTerminalOnEach(random);
  final AgentPlace secondPlace = pickOne(random, AgentPlace.values);
  return (
    implementations: opened.implementations,
    firstPlace: opened.place,
    secondPlace: secondPlace,
  );
}
