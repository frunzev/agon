import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/presentation/pairing_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../workflows/design_workflow/support/moving_on_while_held.dart';
import 'pairing_flow_harness.dart';
import 'support/opened_approval_pages.dart';

const List<String> _decisionLabels = <String>['Approve', 'Reject'];

Future<void> _checkLateAnswer(
  WidgetTester tester,
  Random random, {
  required PairingPage page,
  required String button,
}) async {
  final Completer<void> hold = Completer<void>();
  page.pairing.heldAction = hold;

  await tapButtonLabelled(tester, button);
  await checkMovingOnOutlastsHeldSave(
    tester,
    random: random,
    navigation: page.navigation,
    hold: hold,
  );
}

void main() {
  testWidgets('test_decide_property_a_late_answer_opens_no_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210067);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _checkLateAnswer(
        tester,
        random,
        page: await openApprovalOfRandomRequest(tester, random),
        button: pickOne(random, _decisionLabels),
      );
    }
  });

  testWidgets('test_pair_device_property_a_late_code_opens_no_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210068);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _checkLateAnswer(
        tester,
        random,
        page: await openPairingPage(
          tester,
          size: randomPairingWindow(random),
          route: devicesRoute,
          session: null,
          request: null,
        ),
        button: pairDeviceTitle,
      );
    }
  });
}
