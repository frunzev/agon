import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_stage.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/pending_app_starts.dart';
import 'support/random_old_copies.dart';

const int _mostSilentLooks = 4;
const int _mostLooksAtOnce = 3;
const OldCopyFinding _serverIsBack = OldCopyFinding(
  isServerBack: true,
  oldCopy: null,
);

enum _NextChoice { tryAgain, setUpAgain, useOldCopy }

Future<NodeStartup> _failToReachTheServer(
  PendingAppStarts starts,
  AppServerUnreachable problem,
) async {
  final NodeStartup startup = starts.buildStartup();
  startup.start();
  starts.appStarts.single.completeError(problem);
  await pumpEventQueue();
  return startup;
}

void _choose(NodeStartup startup, _NextChoice choice) {
  switch (choice) {
    case _NextChoice.tryAgain:
      startup.goOnWithRunningNode();
    case _NextChoice.setUpAgain:
      startup.setUpAgain();
    case _NextChoice.useOldCopy:
      startup.useOldCopy();
  }
}

void main() {
  test('test_look_for_old_copy_property_shows_what_is_kept_now', () async {
    final Random random = seededRandom(97501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      final AppServerUnreachable problem = AppServerUnreachable(
        randomText(random),
      );
      final NodeStartup startup = await _failToReachTheServer(starts, problem);

      for (int look = 0; look <= random.nextInt(4); look += 1) {
        final OldCopy? kept = random.nextBool() ? randomOldCopy(random) : null;
        final Future<void> looking = startup.lookForOldCopy();
        starts.oldCopySearches.last.complete(
          OldCopyFinding(isServerBack: false, oldCopy: kept),
        );
        await looking;

        final StartupStage stage = startup.stage;
        expect(stage, isA<StartupFailed>());
        expect((stage as StartupFailed).problem, same(problem));
        expect(stage.oldCopy, same(kept));
      }
    }
  });

  test('test_look_for_old_copy_property_a_late_answer_is_dropped', () async {
    final Random random = seededRandom(97502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      final NodeStartup startup = await _failToReachTheServer(
        starts,
        AppServerUnreachable(randomText(random)),
      );
      final Future<void> looking = startup.lookForOldCopy();

      _choose(startup, pickOne(random, _NextChoice.values));
      starts.oldCopySearches.single.complete(
        OldCopyFinding(
          isServerBack: random.nextBool(),
          oldCopy: randomOldCopy(random),
        ),
      );
      await looking;

      expect(startup.stage, isA<StartupWaiting>());
    }
  });

  test('test_look_for_old_copy_property_only_a_failed_start_looks', () async {
    final Random random = seededRandom(97503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      final NodeStartup startup = starts.buildStartup();
      startup.start();
      if (random.nextBool()) {
        starts.appStarts.single.complete(
          buildGalleryStartedApp(const SectionRoute(AppSection.tasks)),
        );
        await pumpEventQueue();
      }
      final StartupStage stageBefore = startup.stage;

      unawaited(startup.lookForOldCopy());

      expect(starts.oldCopySearches, isEmpty);
      expect(startup.stage, same(stageBefore));
    }
  });

  test(
    'test_look_for_old_copy_property_opens_once_the_server_is_back',
    () async {
      final Random random = seededRandom(97505);

      for (int i = 0; i < propertyIterations; i += 1) {
        final PendingAppStarts starts = PendingAppStarts();
        final NodeStartup startup = await _failToReachTheServer(
          starts,
          AppServerUnreachable(randomText(random)),
        );
        final int silentLooks = random.nextInt(_mostSilentLooks);
        for (int look = 0; look < silentLooks; look += 1) {
          final Future<void> looking = startup.lookForOldCopy();
          starts.oldCopySearches.last.complete(
            OldCopyFinding(
              isServerBack: false,
              oldCopy: random.nextBool() ? randomOldCopy(random) : null,
            ),
          );
          await looking;
        }
        expect(starts.runningNodeStarts, isEmpty);

        final int looksAtOnce = 1 + random.nextInt(_mostLooksAtOnce);
        final List<Future<void>> looks = <Future<void>>[
          for (int look = 0; look < looksAtOnce; look += 1)
            startup.lookForOldCopy(),
        ];
        for (final Completer<OldCopyFinding> search
            in starts.oldCopySearches.skip(silentLooks)) {
          search.complete(_serverIsBack);
        }
        await Future.wait(looks);
        unawaited(startup.lookForOldCopy());

        expect(starts.oldCopySearches, hasLength(silentLooks + looksAtOnce));
        expect(startup.stage, isA<StartupWaiting>());
        expect(starts.runningNodeStarts, hasLength(1));
        expect(starts.everyStartInOrder, hasLength(2));

        final StartedApp started = buildGalleryStartedApp(
          const SectionRoute(AppSection.tasks),
        );
        starts.runningNodeStarts.single.complete(started);
        await pumpEventQueue();
        final StartupStage stage = startup.stage;
        expect((stage as StartupFinished).started, same(started));
      }
    },
  );

  test('test_use_old_copy_property_follows_the_start_on_the_copy', () async {
    final Random random = seededRandom(97504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      final NodeStartup startup = await _failToReachTheServer(
        starts,
        AppServerUnreachable(randomText(random)),
      );

      startup.useOldCopy();
      expect(startup.stage, isA<StartupWaiting>());
      expect(starts.oldCopyStarts, hasLength(1));
      expect(starts.appStarts, hasLength(1));
      expect(starts.newDeviceStarts, isEmpty);

      final Completer<StartedApp> start = starts.oldCopyStarts.single;
      if (random.nextBool()) {
        final StartedApp started = buildGalleryStartedApp(
          const SectionRoute(AppSection.tasks),
        );
        start.complete(started);
        await pumpEventQueue();
        final StartupStage stage = startup.stage;
        expect((stage as StartupFinished).started, same(started));
      } else {
        final StateError refusal = StateError(randomText(random));
        start.completeError(refusal);
        await pumpEventQueue();
        final StartupStage stage = startup.stage;
        expect((stage as StartupFailed).problem, same(refusal));
        expect(stage.oldCopy, isNull);
      }
    }
  });
}
