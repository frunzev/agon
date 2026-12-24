import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/models/app_server_group.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/screens/settings/workspace_settings_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/page_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/random_inputs.dart';
import '../support/server_group_repositories.dart';
import 'settings/support/settings_screen_harness.dart';

const DeviceId _unknownServerId = DeviceId('0123456789abcdef0123456789abcdef');

Future<void> _openSettings(
  WidgetTester tester, {
  required Size size,
  required AppDependencies dependencies,
}) async {
  await pumpApp(
    tester,
    size: size,
    route: const SectionRoute(AppSection.settings),
    dependencies: dependencies,
  );
  await selectSettingsTab(tester, SettingsTab.server);
}

String _describeShownName(DeviceId deviceId) {
  for (final Device device in galleryDevices) {
    if (device.id == deviceId) {
      return device.name;
    }
  }
  return shortenIdentifier(deviceId.value);
}

Finder _findInServerSection(String text) {
  return find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) => widget is PageSection && widget.title == 'App server',
    ),
    matching: find.text(text),
  );
}

void main() {
  testWidgets('test_general_settings_property_every_server_is_named', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9921);
    final List<DeviceId> candidates = <DeviceId>[
      for (final Device device in galleryDevices) device.id,
      _unknownServerId,
    ];

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DeviceId activeServerId = pickOne(random, candidates);
      final List<AppServerMember> members = <AppServerMember>[
        AppServerMember(
          deviceId: activeServerId,
          standing: ServerStanding.active,
          copy: null,
        ),
        for (final DeviceId deviceId in candidates)
          if (deviceId != activeServerId && random.nextBool())
            AppServerMember(
              deviceId: deviceId,
              standing: ServerStanding.backup,
              copy: null,
            ),
      ];
      final AppServerGroup group = AppServerGroup(
        members: members,
        thisDeviceStanding: ThisDeviceStanding.none,
        canKeepBackup: random.nextBool(),
      );
      await _openSettings(
        tester,
        size: desktopSize,
        dependencies: buildDependenciesWithServerGroup(group),
      );

      for (final AppServerMember member in members) {
        final String shownName = _describeShownName(member.deviceId);
        expect(
          _findInServerSection(shownName),
          findsOneWidget,
          reason: shownName,
        );
      }
      expect(
        findServerBackupToggle(),
        group.canKeepBackup ? findsOneWidget : findsNothing,
      );
    }
  });
}
