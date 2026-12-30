import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_stage.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/pending_app_starts.dart';

const SectionRoute _tasksRoute = SectionRoute(AppSection.tasks);

void main() {
  test('test_start_property_waits_until_the_node_answers', () async {
    final PendingAppStarts starts = PendingAppStarts();
    final NodeStartup startup = starts.buildStartup();

    startup.start();

    expect(startup.stage, isA<StartupWaiting>());
    expect(starts.appStarts, hasLength(1));
    final StartedApp started = buildGalleryStartedApp(_tasksRoute);
    starts.appStarts.single.complete(started);
    await pumpEventQueue();
    final StartupStage stage = startup.stage;
    expect(stage, isA<StartupFinished>());
    expect((stage as StartupFinished).started, same(started));
  });

  test('test_start_property_failure_keeps_the_problem', () async {
    final Random random = seededRandom(5201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      final NodeStartup startup = starts.buildStartup();
      final StateError problem = StateError(randomText(random));

      startup.start();
      starts.appStarts.single.completeError(problem);
      await pumpEventQueue();

      final StartupStage stage = startup.stage;
      expect(stage, isA<StartupFailed>());
      expect((stage as StartupFailed).problem, same(problem));
    }
  });

  test('test_start_property_only_the_latest_attempt_decides', () async {
    final Random random = seededRandom(5202);
    for (int i = 0; i < propertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      final NodeStartup startup = starts.buildStartup();
      startup.start();
      final int laterAttempts = random.nextInt(4);
      for (int attempt = 0; attempt < laterAttempts; attempt += 1) {
        if (random.nextBool()) {
          startup.start();
        } else {
          startup.setUpAgain();
        }
      }
      final Completer<StartedApp> latest = starts.everyStartInOrder.last;
      final StartedApp started = buildGalleryStartedApp(_tasksRoute);
      latest.complete(started);
      for (final Completer<StartedApp> earlier in starts.everyStartInOrder) {
        if (!earlier.isCompleted) {
          earlier.completeError(StateError('an earlier attempt'));
        }
      }
      await pumpEventQueue();

      final StartupStage stage = startup.stage;
      expect(stage, isA<StartupFinished>());
      expect((stage as StartupFinished).started, same(started));
    }
  });

  test('test_start_property_tells_listeners_of_each_stage', () async {
    final PendingAppStarts starts = PendingAppStarts();
    final NodeStartup startup = starts.buildStartup();
    final List<Type> stages = <Type>[];
    startup.addListener(() => stages.add(startup.stage.runtimeType));

    startup.start();
    starts.appStarts.single.completeError(StateError('down'));
    await pumpEventQueue();
    startup.start();
    starts.appStarts.last.complete(buildGalleryStartedApp(_tasksRoute));
    await pumpEventQueue();

    expect(stages, <Type>[
      StartupWaiting,
      StartupFailed,
      StartupWaiting,
      StartupFinished,
    ]);
  });
}
