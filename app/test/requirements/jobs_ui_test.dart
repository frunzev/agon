import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/schedule_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'jobs_ui_steps.dart';
import 'jobs_ui_world.dart';
import 'random_runner_literals.dart';
import 'ui_scenarios.dart';

const int _farthestOffsetInQuarters = 48;
const int _minutesPerQuarter = 15;

Duration _randomUtcOffset(Random random) {
  final int quarters =
      random.nextInt(_farthestOffsetInQuarters * 2 + 1) -
      _farthestOffsetInQuarters;
  return Duration(minutes: quarters * _minutesPerQuarter);
}

ScheduleTime _randomTimeOfDay(Random random) {
  return ScheduleTime(
    hour: random.nextInt(Duration.hoursPerDay),
    minute: random.nextInt(Duration.minutesPerHour),
  );
}

void main() {
  for (final Scenario scenario in selectUiScenarios(jobsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<JobsUiWorld>(
        scenario: scenario,
        steps: jobsSteps,
        world: JobsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_list_jobs_property_agon_reads_local_times_anywhere', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final JobsUiWorld world = JobsUiWorld(tester: tester);
      final ScheduleTime localTime = _randomTimeOfDay(random);
      world.utcOffset = _randomUtcOffset(random);
      world.saveDailyJob(randomTaskTitle(random), localTime);

      await world.letAgonLookUpJobs();

      final JsonObject lookedUp = world.readLookedUpJob();
      final JsonObject task = decodeObject(lookedUp['task']);
      final DateTime nextRun = DateTime.parse(
        readField(lookedUp, 'next_run_at', decodeText),
      );
      expect(task['schedule'], encodeSchedule(DailySchedule(at: localTime)));
      expect(nextRun.hour, localTime.hour);
      expect(nextRun.minute, localTime.minute);
    }
  });
}
