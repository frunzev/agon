import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner_agent.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_catalog_json.dart';

void main() {
  test('test_can_run_property_needs_a_logged_in_agent', () {
    final Random random = seededRandom(91021);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = decodeRunner(randomRunnerJson(random));
      for (final RunnerAgent listed in runner.agents) {
        final AgentSubscription subscription = listed.subscription;
        final Iterable<RunnerAgent> loggedIn = runner.agents.where(
          (RunnerAgent reported) =>
              reported.state == AgentLoginState.loggedIn &&
              reported.subscription == subscription,
        );

        expect(runner.canRun(subscription), loggedIn.isNotEmpty);
      }
    }
  });

  test('test_decode_runner_property_older_reports_have_no_agents', () {
    final Random random = seededRandom(91023);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> runnerJson = randomRunnerJson(random)
        ..remove('agents');

      expect(decodeRunner(runnerJson).agents, isEmpty);
    }
  });
}
