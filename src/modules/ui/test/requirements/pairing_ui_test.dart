import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/pair_device/pairing_code_entry_probe.dart';
import '../support/random_inputs.dart';
import '../support/random_shown_invitations.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'pairing_link_ui_steps.dart';
import 'pairing_ui_steps.dart';
import 'pairing_ui_world.dart';
import 'ui_scenarios.dart';

void main() {
  for (final Scenario scenario in selectUiScenarios(pairingFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      try {
        await runScenario<PairingUiWorld>(
          scenario: scenario,
          steps: pairingSteps,
          world: PairingUiWorld(tester: tester),
        );
      } finally {
        debugDefaultTargetPlatformOverride = null;
      }
    });
  }

  testWidgets('test_scan_qr_code_property_a_phone_joins_with_any_code', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1833401);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingUiWorld world = PairingUiWorld(tester: tester);
      final String code = randomValidPairingCode(random);
      await setUpPhone(world);

      await scanPairingCode(world, code);
      expect(world.readFilledCode(), code);

      await pressOn(tester, findPressable('Pair this device'));
      expect(world.app.navigation.currentRoute, isA<PairingDoneRoute>());
    }
  });

  testWidgets('test_copy_pairing_link_property_a_computer_pairs_with_what_'
      'another_device_copied', (WidgetTester tester) async {
    final Random random = seededRandom(1833402);
    try {
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final PairingInvitation shown = randomShownInvitation(random);
        final PairingUiWorld approver = PairingUiWorld(tester: tester);
        await approver.showPairingCode(shown, age: Duration.zero);
        await pressOn(tester, findPressable('Copy pairing link'));
        final PairingInvitation copied = approver.readCopiedInvitation();

        final PairingUiWorld computer = PairingUiWorld(tester: tester);
        await setUpComputer(computer);
        await pastePairingLink(computer, encodePairingInvitation(copied));

        expect(computer.readFilledCode(), shown.code);
        expect(await pairThisComputer(computer), shown.serverAddress);
        expect(computer.app.navigation.currentRoute, isA<PairingDoneRoute>());
      }
    } finally {
      debugDefaultTargetPlatformOverride = null;
    }
  });
}
