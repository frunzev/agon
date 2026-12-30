import 'dart:async';
import 'dart:math';
import 'dart:ui';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/running_node.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../shared/bridge/support/scripted_node_transport.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery_startup.dart';
import '../../../support/random_inputs.dart';
import 'support/quiet_running_node.dart';

const int _iterations = 10;
const int _turnsAfterExit = 12;

enum _StartWithoutNode { waiting, failed, gallery }

StartedApp _buildStartedApp(RunningNode? runningNode) {
  return StartedApp(
    dependencies: buildGalleryDependencies(),
    navigation: AppNavigation(
      initialRoute: const SectionRoute(AppSection.tasks),
    ),
    runningNode: runningNode,
  );
}

Future<NodeStartup> _startWith(AppStart startApp) async {
  final NodeStartup startup = NodeStartup(
    startApp: startApp,
    startAppAsNewDevice: startApp,
    startAppOnOldCopy: startApp,
    startAppSettingDataAside: startApp,
    startAppOnRunningNode: startApp,
    findOldCopy: findNoOldCopy,
    openNetworkReach: openGalleryNetworkReach,
  );
  startup.start();
  await pumpEventQueue();
  return startup;
}

Future<NodeStartup> _startFollowing(QuietRunningNode quietNode) async {
  final RunningNode runningNode = quietNode.build();
  await runningNode.synchronization.start();
  final StartedApp started = _buildStartedApp(runningNode);
  return await _startWith(() async => started);
}

Future<NodeStartup> _startWithoutNode(_StartWithoutNode start, String text) {
  return switch (start) {
    _StartWithoutNode.waiting => _startWith(
      () => Completer<StartedApp>().future,
    ),
    _StartWithoutNode.failed => _startWith(() async => throw StateError(text)),
    _StartWithoutNode.gallery => _startWith(
      () async => _buildStartedApp(null),
    ),
  };
}

void main() {
  test(
    'test_stop_before_exit_property_a_running_node_stops_then_exits',
    () async {
      for (int i = 0; i < _iterations; i += 1) {
        final QuietRunningNode quietNode = QuietRunningNode(
          stopReply: encodeSuccessReply(null),
        );
        final NodeStartup startup = await _startFollowing(quietNode);

        final AppExitResponse response = await startup.stopBeforeExit();
        final int exchangesAtExit = quietNode.transport.exchanges.length;
        await pumpEventQueue(times: _turnsAfterExit);

        expect(response, AppExitResponse.exit);
        expect(quietNode.transport.stopRequests, 1);
        expect(quietNode.transport.exchanges, hasLength(exchangesAtExit));
      }
    },
  );

  test(
    'test_stop_before_exit_property_exits_without_a_running_node',
    () async {
      final Random random = seededRandom(97201);

      for (int i = 0; i < _iterations; i += 1) {
        final _StartWithoutNode start = pickOne(
          random,
          _StartWithoutNode.values,
        );
        final NodeStartup startup = await _startWithoutNode(
          start,
          randomHostileText(random),
        );

        expect(await startup.stopBeforeExit(), AppExitResponse.exit);
      }
    },
  );

  test('test_stop_before_exit_property_a_refused_stop_still_exits', () async {
    final Random random = seededRandom(97202);

    for (int i = 0; i < _iterations; i += 1) {
      final QuietRunningNode quietNode = QuietRunningNode(
        stopReply: encodeErrorReply(randomHostileText(random)),
      );
      final NodeStartup startup = await _startFollowing(quietNode);

      final AppExitResponse response = await startup.stopBeforeExit();

      expect(response, AppExitResponse.exit);
      expect(quietNode.transport.stopRequests, 1);
    }
  });
}
