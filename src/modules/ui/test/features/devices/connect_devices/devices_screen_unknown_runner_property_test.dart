import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/new_terminal_button.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/unknown_device_names.dart';
import 'support/listed_runner_repository.dart';
import 'support/random_devices_page.dart';

void main() {
  testWidgets('test_devices_screen_build_property_a_runner_without_a_device_'
      'offers_no_terminal', (WidgetTester tester) async {
    final Random random = seededRandom(74204);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildRandomDevicesDependencies(
        random,
      );
      await dependencies.workspaceRepository.retryAppServer();
      final Device known = dependencies.deviceRepository.currentDevice();
      final Runner unknownRunner = randomOnlineRunnerOn(
        random,
        randomUnknownDeviceNames(random).deviceId,
      );

      await pumpDevicesPage(
        tester,
        random: random,
        dependencies: replaceRepositories(
          dependencies,
          runnerRepository: ListedRunnerRepository(<Runner>[
            unknownRunner,
            randomOnlineRunnerOn(random, known.id),
          ]),
        ),
      );

      expect(tester.takeException(), isNull);
      final NewTerminalButton button = tester.widget<NewTerminalButton>(
        find.byType(NewTerminalButton),
      );
      expect(button.runners, <Device>[known]);
    }
  });
}
