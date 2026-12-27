import 'dart:math';

import 'package:agent_orchestration/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/startup/pair_again_page.dart';
import 'package:agent_orchestration/startup/set_up_again_button.dart';
import 'package:agent_orchestration/startup/startup_pages.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import '../support/random_windows.dart';
import 'support/failing_startup_gate.dart';
import 'support/pending_app_starts.dart';

const int _mostRefusals = 3;

Future<PendingAppStarts> _pumpFailure(
  WidgetTester tester,
  Random random,
  Object problem,
) async {
  final PendingAppStarts starts = PendingAppStarts();
  await pumpGateFailingWith(
    tester,
    size: randomPhoneOrDesktopWindowSize(random),
    starts: starts,
    problem: problem,
  );
  return starts;
}

void main() {
  testWidgets('test_pair_again_page_property_shown_for_every_such_refusal', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97521);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpFailure(
        tester,
        random,
        DeviceToPairAgain(randomWordPhrase(random)),
      );

      expect(tester.takeException(), isNull);
      expect(find.text(pairAgainTitle), findsOneWidget);
      expect(find.text(enterPairingCodeLabel), findsOneWidget);
      expect(find.text(retryStartupLabel), findsOneWidget);
    }
  });

  testWidgets('test_pair_again_page_property_never_shown_for_others', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97522);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String message = randomWordPhrase(random);
      final Object problem = pickOne(random, <Object>[
        PeopleFacingRefusal(message),
        AppServerUnreachable(message),
        StateError(message),
      ]);

      await _pumpFailure(tester, random, problem);

      expect(find.text(pairAgainTitle), findsNothing);
      expect(find.text(enterPairingCodeLabel), findsNothing);
    }
  });

  testWidgets('test_pair_again_page_property_deletes_only_when_confirmed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97523);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpFailure(
        tester,
        random,
        DeviceToPairAgain(randomWordPhrase(random)),
      );
      final int refusals = random.nextInt(_mostRefusals);

      for (int refusal = 0; refusal < refusals; refusal += 1) {
        await tapStartupChoice(tester, enterPairingCodeLabel);
        await tapStartupChoice(tester, keepDeviceDataLabel);
      }
      await tapStartupChoice(tester, enterPairingCodeLabel);
      expect(starts.newDeviceStarts, isEmpty);
      await tester.tap(find.text(deleteDeviceDataLabel));
      await tester.pump();
      await tester.pump();

      expect(starts.newDeviceStarts, hasLength(1));
      expect(starts.appStarts, hasLength(1));
    }
  });

  testWidgets('test_pair_again_page_property_trying_again_keeps_the_data', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97524);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpFailure(
        tester,
        random,
        DeviceToPairAgain(randomWordPhrase(random)),
      );

      await tester.tap(find.text(retryStartupLabel));
      await tester.pump();

      expect(starts.appStarts, hasLength(2));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });
}
