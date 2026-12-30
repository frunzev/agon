import 'dart:io';

import 'package:agent_orchestration/features/devices/pair_device/pairing_code_entry_screen.dart';
import 'package:agent_orchestration/features/devices/pair_device/server_hosting.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/recording_pairing_repository.dart';

final TargetPlatformVariant _onMac = TargetPlatformVariant.only(
  TargetPlatform.macOS,
);
Future<AppNavigation> _pumpCodeEntry(
  WidgetTester tester, {
  required DeviceRole role,
  required RecordingPairingRepository pairing,
}) {
  return pumpApp(
    tester,
    size: desktopSize,
    route: PairingCodeEntryRoute(role),
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      pairingRepository: pairing,
    ),
  );
}

const Set<TargetPlatform> _computers = <TargetPlatform>{
  TargetPlatform.macOS,
  TargetPlatform.linux,
  TargetPlatform.windows,
};

void main() {
  test('test_list_setup_roles_property_phones_only_get_client_only', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      final List<DeviceRole> roles = listSetupRoles(platform);

      if (_computers.contains(platform)) {
        expect(roles, <DeviceRole>[
          DeviceRole.clientAndRunner,
          DeviceRole.client,
          DeviceRole.runner,
        ]);
      } else {
        expect(roles, <DeviceRole>[DeviceRole.client]);
      }
    }
  });

  test('test_can_host_app_server_property_computers_that_are_clients', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      for (final DeviceRole role in DeviceRole.values) {
        final bool isClientComputer =
            _computers.contains(platform) && role != DeviceRole.runner;

        expect(
          canHostAppServer(platform: platform, role: role),
          isClientComputer,
          reason: '$platform $role',
        );
      }
    }
  });

  testWidgets('test_pairing_code_entry_property_server_link_follows_role', (
    WidgetTester tester,
  ) async {
    for (final DeviceRole role in DeviceRole.values) {
      await _pumpCodeEntry(
        tester,
        role: role,
        pairing: RecordingPairingRepository(hostingProblem: null),
      );

      final bool offersHosting = role != DeviceRole.runner;
      expect(
        find.text(makeThisComputerTheServerLabel).evaluate().isNotEmpty,
        offersHosting,
        reason: '$role',
      );
      expect(
        find.text(noOtherDevicesText).evaluate().isNotEmpty,
        offersHosting,
      );
      expect(find.text('App server address'), findsNothing);
    }
  }, variant: _onMac);

  testWidgets('test_pairing_code_entry_property_server_choice_is_a_button', (
    WidgetTester tester,
  ) async {
    for (final DeviceRole role in DeviceRole.values) {
      await _pumpCodeEntry(
        tester,
        role: role,
        pairing: RecordingPairingRepository(hostingProblem: null),
      );

      final Finder serverButton = find.widgetWithText(
        AppButton,
        makeThisComputerTheServerLabel,
      );
      final int expectedButtons = role == DeviceRole.runner ? 0 : 1;
      expect(serverButton, findsNWidgets(expectedButtons), reason: '$role');
    }
  }, variant: _onMac);

  testWidgets('test_host_app_server_property_registers_the_first_workspace', (
    WidgetTester tester,
  ) async {
    for (final DeviceRole role in <DeviceRole>[
      DeviceRole.clientAndRunner,
      DeviceRole.client,
    ]) {
      final RecordingPairingRepository pairing = RecordingPairingRepository(
        hostingProblem: null,
      );
      final AppNavigation navigation = await _pumpCodeEntry(
        tester,
        role: role,
        pairing: pairing,
      );

      await tapVisible(tester, find.text(makeThisComputerTheServerLabel));
      await pumpFrames(tester);

      final AppRoute done = navigation.currentRoute;
      expect(done, isA<PairingDoneRoute>());
      expect((done as PairingDoneRoute).outcome.workspaceNames, <String>[
        firstWorkspaceName,
      ]);
      expect(pairing.hostedAccountRequests, <HostedAccountRequest>[
        (
          workspaceName: firstWorkspaceName,
          deviceName: suggestDeviceName(Platform.localHostname),
          role: role,
        ),
      ]);
      expect(pairing.joinServerAddresses, isEmpty);
      expect(find.text('Account created'), findsOneWidget);
      expect(firstWorkspaceName, 'personal');
    }
  }, variant: _onMac);

  testWidgets('test_join_with_code_property_typed_code_sends_no_address', (
    WidgetTester tester,
  ) async {
    final RecordingPairingRepository pairing = RecordingPairingRepository(
      hostingProblem: null,
    );
    final AppNavigation navigation = await _pumpCodeEntry(
      tester,
      role: DeviceRole.runner,
      pairing: pairing,
    );

    await enterFieldText(tester, label: 'Pairing code', text: '4F7K2-Q9XMD');
    await tapVisible(tester, find.text('Pair this Mac'));
    await pumpFrames(tester);

    expect(navigation.currentRoute, isA<PairingDoneRoute>());
    expect(pairing.joinServerAddresses, <String?>[null]);
  }, variant: _onMac);
}
