import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'jobs_run_ui_steps.dart';
import 'jobs_ui_steps.dart';
import 'jobs_ui_world.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'ui_scenarios.dart';

const int _farthestOffsetInQuarters = 48;
const int _minutesPerQuarter = 15;
const int _mostEarlierRuns = 4;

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
        steps: <JobsUiStep>[...jobsSteps, ...jobsRunSteps],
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

  testWidgets('test_open_last_run_property_opens_the_newest_of_all_runs', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1828101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final JobsUiWorld world = JobsUiWorld(tester: tester);
      await runJob(world, randomTaskTitle(random));
      final int earlierRunCount = random.nextInt(_mostEarlierRuns);
      for (int count = 0; count < earlierRunCount; count += 1) {
        await startJobAgain(world);
      }
      final int newestNumber = 1 + earlierRunCount;
      await world.app.openApp(JobDetailRoute(world.job.id));

      await pressOn(tester, findPressable('Open the last run'));

      final TaskRunRoute shownPage =
          world.app.navigation.currentRoute as TaskRunRoute;
      expect(
        world.app.dependencies.taskRepository.findRun(shownPage.runId).number,
        newestNumber,
      );
    }
  });
}
