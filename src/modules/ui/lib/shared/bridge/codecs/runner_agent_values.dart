import 'package:agent_orchestration/shared/bridge/codecs/agent_subscription_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/runner_agent.dart';

RunnerAgent decodeRunnerAgent(Object? json) {
  final JsonObject fields = decodeObject(json);
  return RunnerAgent(
    agent: readField(fields, 'agent', AgentKind.decode),
    subscriptionNumber: readSubscriptionNumber(fields),
    place: readField(fields, 'place', AgentPlace.decode),
    state: readField(fields, 'state', AgentLoginState.decode),
  );
}

JsonObject encodeRunnerAgent(RunnerAgent reported) {
  return <String, Object?>{
    'agent': reported.agent.wireName,
    ...writeSubscriptionNumber(reported.subscriptionNumber),
    'place': reported.place.wireName,
    'state': reported.state.wireName,
  };
}
