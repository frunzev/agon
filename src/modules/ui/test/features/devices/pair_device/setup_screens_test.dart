import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/devices_screen.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_done_screen.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';

const Map<DeviceRole, String> _roleChoiceTitles = <DeviceRole, String>{
  DeviceRole.clientAndRunner: 'Client and runner',
  DeviceRole.client: 'Client only',
  DeviceRole.runner: 'Runner only',
};

Future<void> fillJoinForm(WidgetTester tester, {required String code}) async {
  await enterFieldText(tester, label: 'Pairing code', text: code);
}

final TargetPlatformVariant _onMac = TargetPlatformVariant.only(
  TargetPlatform.macOS,
);

void main() {
  testWidgets('test_setup_flow_property_chosen_role_reaches_pairing_done', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9951);

    for (int i = 0; i < DeviceRole.values.length; i += 1) {
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final AppNavigation navigation = await pumpApp(
        tester,
        size: phoneSize,
        route: const SetupRoleRoute(),
        dependencies: buildGalleryDependencies(),
      );

      await tapVisible(tester, find.text(_roleChoiceTitles[role]!));
      await pumpFrames(tester);
      await tapVisible(tester, find.text('Continue'));
      await pumpFrames(tester);
      expect(navigation.currentRoute, PairingCodeEntryRoute(role));

      await fillJoinForm(tester, code: '4f7k2 q9xmd');
      await tapVisible(tester, find.text('Pair this Mac'));
      await pumpFrames(tester);

      final AppRoute done = navigation.currentRoute;
      expect(done, isA<PairingDoneRoute>());
      expect((done as PairingDoneRoute).outcome.role, role);
      expect(navigation.routes.length, 2);
    }
  }, variant: _onMac);

  testWidgets('test_join_form_property_only_valid_input_is_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9952);
    const List<String> codes = <String>[
      '4F7K2-Q9XMD',
      '4F7K2-Q9XM',
      '',
      '4f7k2q9xmd',
    ];

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String code = pickOne(random, codes);
      final bool isValid = code.replaceAll('-', '').length == 10;
      final AppNavigation navigation = await pumpApp(
        tester,
        size: desktopSize,
        route: const PairingCodeEntryRoute(DeviceRole.client),
        dependencies: buildGalleryDependencies(),
      );

      await fillJoinForm(tester, code: code);
      await tapVisible(tester, find.text('Pair this Mac'));
      await pumpFrames(tester);

      expect(navigation.currentRoute is PairingDoneRoute, isValid);
    }
  }, variant: _onMac);

  test(
    'test_choose_route_after_pairing_property_runners_if_it_runs_tasks',
    () {
      for (final DeviceRole role in DeviceRole.values) {
        final AppRoute route = chooseRouteAfterPairing(role);
        final bool runsTasks = role != DeviceRole.client;

        expect(route == const SectionRoute(AppSection.devices), runsTasks);
        expect(route == const SectionRoute(AppSection.tasks), !runsTasks);
      }
    },
  );

  testWidgets('test_pairing_done_property_done_opens_what_the_role_needs', (
    WidgetTester tester,
  ) async {
    for (final DeviceRole role in DeviceRole.values) {
      final AppNavigation navigation = await pumpApp(
        tester,
        size: desktopSize,
        route: PairingCodeEntryRoute(role),
        dependencies: buildGalleryDependencies(),
      );

      await fillJoinForm(tester, code: '4F7K2-Q9XMD');
      await tapVisible(tester, find.text('Pair this Mac'));
      await pumpFrames(tester);
      expect(find.text('Paired'), findsOneWidget);
      await tapVisible(tester, find.text('Done'));
      await pumpFrames(tester);

      expect(navigation.currentRoute, chooseRouteAfterPairing(role));
      expect(navigation.routes.length, 1);
      expect(
        find.byType(DevicesScreen).evaluate().isNotEmpty,
        role != DeviceRole.client,
      );
      expect(find.text('Approvals'), findsWidgets);
    }
  }, variant: _onMac);
}
