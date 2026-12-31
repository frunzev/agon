import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/agent_login_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/agent_subscription_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/runner_agent_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/agent_login_commands.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../support/agent_login_command_shapes.dart';
import '../support/random_agent_choice_json.dart';
import '../support/random_work_json.dart';

const String _field = 'subscription';

void main() {
  test('test_subscription_number_property_survives_every_shape', () {
    final Random random = seededRandom(1820201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> number = randomSubscriptionJson(random);
      final Map<String, Object?> choice = <String, Object?>{
        ...randomAgentChoiceJson(random),
        ...number,
      };
      final Map<String, Object?> doer = <String, Object?>{
        ...choice,
        'kind': 'one_agent',
      };
      final Map<String, Object?> step = <String, Object?>{
        ...randomWorkflowAgentJson(random),
        ...number,
      };
      final Map<String, Object?> reported = randomRunnerAgentJson(random);
      final Map<String, Object?> login = <String, Object?>{
        ...randomAgentLoginJson(random)! as Map<String, Object?>,
        ...number,
      };

      expect(encodeAgentChoice(decodeAgentChoice(choice)), choice);
      expect(encodeTaskDoer(decodeTaskDoer(doer)), doer);
      expect(encodeWorkflowAgent(decodeWorkflowAgent(step)), step);
      expect(encodeRunnerAgent(decodeRunnerAgent(reported)), reported);
      expect(node.AgentLoginView.fromJson(login).toJson(), login);
    }
  });

  test(
    'test_write_subscription_number_property_the_first_stays_unwritten',
    () {
      final Random random = seededRandom(1820202);
      for (int i = 0; i < propertyIterations; i += 1) {
        final AgentSubscription subscription = randomSubscription(random);
        final Map<String, Object?> login = StartAgentLoginCommand(
          agent: subscription.agent,
          place: AgentPlace.localProcess,
          subscriptionNumber: subscription.number,
        ).arguments;
        final Map<String, Object?> removal = RemoveAgentSubscriptionCommand(
          subscription: subscription,
          place: pickOne(random, AgentPlace.values),
        ).arguments;

        for (final Map<String, Object?> written in <Map<String, Object?>>[
          writeSubscriptionNumber(subscription.number),
          login,
          removal,
        ]) {
          expect(written.containsKey(_field), !subscription.isFirst);
          expect(readSubscriptionNumber(written), subscription.number);
        }
      }
    },
  );

  test('test_read_subscription_number_property_refuses_less_than_one', () {
    final Random random = seededRandom(1820203);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> broken = <String, Object?>{
        _field: -random.nextInt(9),
      };

      expect(() => readSubscriptionNumber(broken), throwsFormatException);
    }
  });
}
