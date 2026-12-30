import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';

import '../../../support/random_inputs.dart';
import 'node_json_primitives.dart';
import 'node_wire_names.dart';

const int _mostExtraSubscriptions = 5;

Map<String, Object?> randomSubscriptionJson(Random random) {
  return <String, Object?>{
    if (random.nextBool())
      'subscription': 2 + random.nextInt(_mostExtraSubscriptions),
  };
}

Map<String, Object?> randomModelAndEffortJson(Random random) {
  return <String, Object?>{
    if (random.nextBool()) 'model': randomText(random),
    if (random.nextBool()) 'effort': pickOne(random, nodeAgentEfforts),
  };
}

Map<String, Object?> randomAgentChoiceJson(Random random) {
  return <String, Object?>{
    'agent': pickOne(random, nodeAgentKinds),
    ...randomModelAndEffortJson(random),
  };
}

AgentChoice randomAgentChoice(Random random) {
  return decodeAgentChoice(randomAgentChoiceJson(random));
}

AgentChoice randomChoiceOf(Random random, AgentKind agent) {
  return decodeAgentChoice(<String, Object?>{
    'agent': agent.wireName,
    ...randomModelAndEffortJson(random),
  });
}

Map<String, Object?> randomRunnerAgentJson(Random random) {
  return <String, Object?>{
    'agent': pickOne(random, nodeAgentKinds),
    ...randomSubscriptionJson(random),
    'place': pickOne(random, nodeAgentPlaces),
    'state': pickOne(random, nodeAgentLoginStates),
  };
}

Map<String, Object?> _randomAgentModelJson(Random random) {
  return <String, Object?>{
    'identifier': randomText(random),
    'name': randomText(random),
    'detail': randomText(random),
  };
}

Map<String, Object?> _randomEffortLevelJson(Random random) {
  return <String, Object?>{
    'value': pickOne(random, nodeAgentEfforts),
    'name': randomText(random),
    'detail': randomText(random),
  };
}

Map<String, Object?> _randomAgentOfferJson(Random random) {
  return <String, Object?>{
    'agent': pickOne(random, nodeAgentKinds),
    'name': randomText(random),
    'models': randomListOf(random, _randomAgentModelJson),
    'default_model': randomText(random),
    'efforts': randomListOf(random, _randomEffortLevelJson),
  };
}

Map<String, Object?> randomAgentCatalogJson(Random random) {
  return <String, Object?>{
    'agents': randomListOf(random, _randomAgentOfferJson),
  };
}
