import 'dart:math';

import 'package:agent_orchestration/features/agents/run_agent/runner_detail_screen.dart';
import 'package:agent_orchestration/features/devices/connect_devices/connections_section.dart';
import 'package:agent_orchestration/features/main_window/settings/computer_permissions_section.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_runner_presence.dart';
import '../../main_window/settings/support/start_at_login_harness.dart';

const String _devicesBackLabel = 'Devices';

List<Device> _listRunnerOnlyDevices() {
  return <Device>[
    for (final Device device in galleryDevices)
      if (roleShowsOnlyRunnerStatus(device.role)) device,
  ];
}

AppDependencies _buildDependenciesOn(Device device, Random random) {
  final RecordedRunnerPresence recorded = RecordedRunnerPresence(
    isStartAtLoginChosen: random.nextBool(),
  );
  return replaceRepositories(
    buildGalleryDependencies(),
    deviceRepository: FakeDeviceRepository(
      devices: galleryDevices,
      currentDeviceId: device.id,
      peerAddressProblem: null,
      gitlessFolderPaths: const <String>{},
    ),
    runnerPresence: recorded.presence,
  );
}

void main() {
  testWidgets('test_runner_detail_screen_property_runner_home_has_its_own_'
      'settings', (WidgetTester tester) async {
    final Random random = seededRandom(150301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Device device = pickOne(random, _listRunnerOnlyDevices());
      final AppSection section = pickOne(random, AppSection.values);
      await pumpApp(
        tester,
        size: pickOne(random, <Size>[phoneSize, desktopSize]),
        route: SectionRoute(section),
        dependencies: _buildDependenciesOn(device, random),
      );

      final RunnerDetailScreen shown = tester.widget<RunnerDetailScreen>(
        find.byType(RunnerDetailScreen),
      );
      expect(shown.deviceId, device.id, reason: section.label);
      expect(findStartAtLoginToggle(), findsOneWidget);
      expect(find.text(thisComputerTitle), findsOneWidget);
      expect(find.byType(ComputerPermissionsSection), findsOneWidget);
      expect(find.byType(ConnectionsSection), findsOneWidget);
      expect(find.text(_devicesBackLabel), findsNothing);
    }
  });
}
