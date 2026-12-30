import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/hosting_problem.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_windows.dart';
import 'support/failing_startup_gate.dart';
import 'support/pending_app_starts.dart';

const int _mostRefusals = 3;
const Offset _outsideTheDialog = Offset(1, 1);

enum _Refusal { keepData, tapOutside }

Future<PendingAppStarts> _pumpDamagedDevice(
  WidgetTester tester,
  Random random,
) async {
  final PendingAppStarts starts = PendingAppStarts();
  await pumpGateFailingWith(
    tester,
    size: randomPhoneOrDesktopWindowSize(random),
    starts: starts,
    problem: HostingProblem(
      randomWordPhrase(random),
      kind: node.HostingProblemKind.recordDamaged,
    ),
  );
  return starts;
}

Future<void> _refuseDeletion(WidgetTester tester, _Refusal refusal) async {
  switch (refusal) {
    case _Refusal.keepData:
      await tapStartupChoice(tester, keepDeviceDataLabel);
    case _Refusal.tapOutside:
      await tester.tapAt(_outsideTheDialog);
      await tester.pumpAndSettle();
  }
}

void main() {
  testWidgets('test_set_up_again_button_property_asking_deletes_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97401);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpDamagedDevice(tester, random);

      await tapStartupChoice(tester, setUpDeviceAgainLabel);

      expect(tester.takeException(), isNull);
      expect(find.byType(SetUpAgainDialog), findsOneWidget);
      expect(find.text(keepDeviceDataLabel), findsOneWidget);
      expect(find.text(deleteDeviceDataLabel), findsOneWidget);
      expect(starts.newDeviceStarts, isEmpty);
    }
  });

  testWidgets('test_set_up_again_button_property_no_refusal_deletes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97402);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpDamagedDevice(tester, random);
      final int refusals = 1 + random.nextInt(_mostRefusals);

      for (int refusal = 0; refusal < refusals; refusal += 1) {
        await tapStartupChoice(tester, setUpDeviceAgainLabel);
        await _refuseDeletion(tester, pickOne(random, _Refusal.values));
      }

      expect(find.byType(SetUpAgainDialog), findsNothing);
      expect(find.text(retryStartupLabel), findsOneWidget);
      expect(find.text(setUpDeviceAgainLabel), findsOneWidget);
      expect(starts.appStarts, hasLength(1));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });

  testWidgets('test_set_up_again_button_property_confirming_deletes_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97403);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpDamagedDevice(tester, random);
      final int refusals = random.nextInt(_mostRefusals);
      for (int refusal = 0; refusal < refusals; refusal += 1) {
        await tapStartupChoice(tester, setUpDeviceAgainLabel);
        await _refuseDeletion(tester, pickOne(random, _Refusal.values));
      }

      await tapStartupChoice(tester, setUpDeviceAgainLabel);
      await tapStartupChoice(tester, deleteDeviceDataLabel);

      expect(find.byType(StartupWaitingPage), findsOneWidget);
      expect(starts.appStarts, hasLength(1));
      expect(starts.newDeviceStarts, hasLength(1));
    }
  });

  testWidgets('test_set_up_again_button_property_trying_again_never_asks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97404);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpDamagedDevice(tester, random);

      await tester.tap(find.text(retryStartupLabel));
      await tester.pump();

      expect(find.byType(SetUpAgainDialog), findsNothing);
      expect(starts.appStarts, hasLength(2));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });
}
