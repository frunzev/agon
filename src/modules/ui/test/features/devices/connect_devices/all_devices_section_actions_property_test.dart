import 'dart:math';

import 'package:agent_orchestration/features/devices/revoke_device/last_clients.dart';
import 'package:agent_orchestration/features/devices/revoke_device/let_in_devices.dart';
import 'package:agent_orchestration/features/devices/revoke_device/revoke_device_dialog.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_data_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_pairing.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';
import '../../../support/screens/refused_action_properties.dart';
import 'support/other_live_devices.dart';
import 'support/random_devices_page.dart';

const String _pairLabel = 'Pair a device';
const String _revokeLabel = 'Revoke';
const String _keepLabel = 'Keep device';
const String _confirmRevokeLabel = 'Revoke device';
const String _revokeWithLetInLabel = 'Revoke it and all it let in';
const int _mostMinutesAway = 30;

AppDependencies _withPairingSession(
  AppDependencies base,
  PairingSession? session,
) {
  return replaceRepositories(
    base,
    pairingRepository: FakePairingRepository(
      session: session,
      request: null,
      clock: base.clock,
      deviceRepository: base.deviceRepository as FakeDeviceRepository,
      joinOutcome: galleryPairingOutcome,
    ),
  );
}

PairingSession _sessionEndingIn(Random random, DateTime end) {
  return PairingSession(
    code: 'CODE-${random.nextInt(1 << 20)}',
    serverAddress: galleryPairingSession.serverAddress,
    expiresAt: end,
  );
}

Duration _randomMinutes(Random random) {
  return Duration(minutes: 1 + random.nextInt(_mostMinutesAway));
}

Future<AppNavigation> _pressPair(
  WidgetTester tester,
  Random random,
  AppDependencies dependencies,
) async {
  final AppNavigation navigation = await pumpDevicesPage(
    tester,
    random: random,
    dependencies: dependencies,
  );
  await tapButtonLabelled(tester, _pairLabel);
  return navigation;
}

Finder _findInDialog(String text) {
  return find.descendant(
    of: find.byType(RevokeDeviceDialog),
    matching: find.text(text, findRichText: true),
  );
}

Future<void> _openRevokeDialog(WidgetTester tester, Device device) async {
  final Finder row = findSectionRow(allDevicesSectionTitle, device.id);
  final Finder revoke = findTextInRow(row, _revokeLabel);
  await tester.ensureVisible(revoke);
  await tester.tap(revoke);
  await pumpFrames(tester);
}

typedef _RevokeDialogCheck = Future<void> Function(
  WidgetTester tester,
  AppDependencies dependencies,
  Device device,
);

Future<void> _checkEachRevokeDialog(
  WidgetTester tester, {
  required int seed,
  required _RevokeDialogCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final AppDependencies dependencies = buildRandomDevicesDependencies(
      random,
    );
    await pumpCompactDevicesPage(
      tester,
      random: random,
      dependencies: dependencies,
    );
    final Device? device = pickOtherLiveDevice(random, dependencies);
    if (device == null) {
      continue;
    }

    await _openRevokeDialog(tester, device);
    await check(tester, dependencies, device);
  }
}

Future<void> _expectDialogStatesTheDeviceFacts(
  WidgetTester tester,
  AppDependencies dependencies,
  Device device,
) async {
  final DateTime now = dependencies.clock.now();
  final List<Device> devices = dependencies.deviceRepository.listDevices();
  final String workspaceNames = describeWorkspaceNames(
    device.workspaces,
    galleryCatalog,
  );
  final String? workspaceLoss = describeWorkspaceLoss(
    listWorkspacesOnlyOpenedBy(device: device, devices: devices).length,
  );
  final List<String> facts = <String>[
    'Revoke ${device.name}?',
    describeDeviceRole(
      role: device.role,
      serverMember: findAppServerMember(
        group: dependencies.workspaceRepository.findAppServerGroup(),
        deviceId: device.id,
      ),
    ),
    describeLastSeen(device.lastSeen, now),
    describeDevicePairing(device, DeviceNames(devices)),
    if (workspaceNames.isNotEmpty) workspaceNames,
    ?workspaceLoss,
  ];
  for (final String fact in facts) {
    expect(_findInDialog(fact), findsOneWidget, reason: fact);
  }
  expect(
    find.textContaining('nobody can open'),
    workspaceLoss == null ? findsNothing : findsOneWidget,
  );
  await tapButtonLabelled(tester, _keepLabel);
}

Future<void> _expectKeepingChangesNothing(
  WidgetTester tester,
  AppDependencies dependencies,
  Device device,
) async {
  await tapButtonLabelled(tester, _keepLabel);

  final Device kept = dependencies.deviceRepository.findDevice(device.id);
  expect(kept.revoked, isFalse);
  expect(find.text(_confirmRevokeLabel), findsNothing);
  expect(findSectionRow(allDevicesSectionTitle, device.id), findsOneWidget);
}

Future<void> _expectRevokedDeviceLeavesBothLists(
  WidgetTester tester,
  AppDependencies dependencies,
  Device device,
) async {
  await tapButtonLabelled(tester, _confirmRevokeLabel);

  final Device revoked = dependencies.deviceRepository.findDevice(device.id);
  expect(tester.takeException(), isNull);
  expect(revoked.revoked, isTrue);
  expect(findSectionRow(allDevicesSectionTitle, device.id), findsNothing);
  expect(findSectionRow(workspaceSectionTitle, device.id), findsNothing);
}

Future<void> _expectWholeDescentIsRevoked(
  WidgetTester tester,
  AppDependencies dependencies,
  Device device,
) async {
  final List<Device> before = dependencies.deviceRepository.listDevices();
  final List<Device> letIn = listDevicesLetInBy(
    deviceId: device.id,
    thisDeviceId: dependencies.deviceRepository.currentDevice().id,
    devices: before,
  );
  if (letIn.isEmpty) {
    expect(find.text(_revokeWithLetInLabel), findsNothing);
    return;
  }

  await tapButtonLabelled(tester, _revokeWithLetInLabel);

  final Set<DeviceId> expected = <DeviceId>{
    device.id,
    for (final Device other in letIn) other.id,
    for (final Device other in before)
      if (other.revoked) other.id,
  };
  final Set<DeviceId> revoked = <DeviceId>{
    for (final Device other in dependencies.deviceRepository.listDevices())
      if (other.revoked) other.id,
  };
  expect(revoked, expected);
}

void main() {
  testWidgets('test_show_pairing_code_property_starts_a_code_if_none_shows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = _withPairingSession(
        buildRandomDevicesDependencies(random),
        null,
      );

      final AppNavigation navigation = await _pressPair(
        tester,
        random,
        dependencies,
      );

      expect(dependencies.pairingRepository.findActiveSession(), isNotNull);
      expect(navigation.currentRoute, const PairingCodeRoute());
    }
  });

  testWidgets('test_show_pairing_code_property_keeps_the_showing_code', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies base = buildRandomDevicesDependencies(random);
      final DateTime end = base.clock.now().add(_randomMinutes(random));
      final PairingSession showing = _sessionEndingIn(random, end);
      final AppDependencies dependencies = _withPairingSession(base, showing);

      final AppNavigation navigation = await _pressPair(
        tester,
        random,
        dependencies,
      );

      final PairingSession? active = dependencies.pairingRepository
          .findActiveSession();
      expect(active?.code, showing.code);
      expect(navigation.currentRoute, const PairingCodeRoute());
    }
  });

  testWidgets('test_show_pairing_code_property_replaces_an_expired_code', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73403);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies base = buildRandomDevicesDependencies(random);
      final DateTime now = base.clock.now();
      final PairingSession expired = _sessionEndingIn(
        random,
        now.subtract(_randomMinutes(random)),
      );
      final AppDependencies dependencies = _withPairingSession(base, expired);

      await _pressPair(tester, random, dependencies);

      final PairingSession? active = dependencies.pairingRepository
          .findActiveSession();
      expect(active, isNotNull);
      expect(active!.expiresAt.isAfter(now), isTrue);
      expect(active.code, isNot(expired.code));
    }
  });

  testWidgets('test_review_revoke_property_dialog_states_the_device_facts', (
    WidgetTester tester,
  ) async {
    await _checkEachRevokeDialog(
      tester,
      seed: 73404,
      check: _expectDialogStatesTheDeviceFacts,
    );
  });

  testWidgets('test_review_revoke_property_keeping_changes_nothing', (
    WidgetTester tester,
  ) async {
    await _checkEachRevokeDialog(
      tester,
      seed: 73405,
      check: _expectKeepingChangesNothing,
    );
  });

  testWidgets('test_review_revoke_property_revoked_device_leaves_both_lists', (
    WidgetTester tester,
  ) async {
    await _checkEachRevokeDialog(
      tester,
      seed: 73406,
      check: _expectRevokedDeviceLeavesBothLists,
    );
  });

  testWidgets('test_review_revoke_property_all_it_let_in_go_with_it', (
    WidgetTester tester,
  ) async {
    await _checkEachRevokeDialog(
      tester,
      seed: 73407,
      check: _expectWholeDescentIsRevoked,
    );
  });
}
