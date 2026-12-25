import 'dart:math';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/agent_place.dart';
import 'package:agent_orchestration/data/models/runner_agent.dart';

import '../../support/random_inputs.dart';
import 'support/value_equality_properties.dart';

void main() {
  testValueEqualityProperties(
    ValueEquality<RunnerAgent>(
      typeName: 'runner_agent',
      seed: 692201,
      randomValue: (Random random) => RunnerAgent(
        agent: pickOne(random, AgentKind.values),
        place: pickOne(random, AgentPlace.values),
        state: pickOne(random, AgentLoginState.values),
      ),
      copyValue: (RunnerAgent agent) => RunnerAgent(
        agent: agent.agent,
        place: agent.place,
        state: agent.state,
      ),
      haveSameFields: (RunnerAgent first, RunnerAgent second) =>
          first.agent == second.agent &&
          first.place == second.place &&
          first.state == second.state,
      otherKinds: <Object>[
        AgentKind.codex,
        AgentPlace.container,
        AgentLoginState.loggedIn,
      ],
    ),
  );
}
