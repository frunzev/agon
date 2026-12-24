import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner_agent.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_catalog_json.dart';
import '../../support/random_inputs.dart';

void main() {
  test('test_can_run_property_needs_a_logged_in_agent', () {
    final Random random = seededRandom(91021);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = decodeRunner(randomRunnerJson(random));
      for (final AgentKind agent in AgentKind.values) {
        final Iterable<RunnerAgent> loggedIn = runner.agents.where(
          (RunnerAgent reported) =>
              reported.state == AgentLoginState.loggedIn &&
              reported.agent == agent,
        );

        expect(runner.canRun(agent), loggedIn.isNotEmpty);
      }
    }
  });

  test('test_as_paused_property_keeps_the_reported_agents', () {
    final Random random = seededRandom(91022);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = decodeRunner(randomRunnerJson(random));

      expect(runner.asPaused().agents, runner.agents);
      expect(runner.asAcceptingNewRuns().agents, runner.agents);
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
