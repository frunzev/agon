import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/other_device_data_page.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/repository/data_of_another_device.dart';
import 'package:agent_orchestration/shared/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/failing_startup_gate.dart';
import 'support/pending_app_starts.dart';

void main() {
  testWidgets('test_other_device_data_page_property_says_nothing_is_lost', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97531);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRandomGateFailingWith(
        tester,
        random,
        DataOfAnotherDevice(randomWordPhrase(random)),
      );

      expect(tester.takeException(), isNull);
      expect(find.text(otherDeviceDataTitle), findsOneWidget);
      expect(find.text(otherDeviceDataMessage), findsOneWidget);
      expect(find.text(pairThisDeviceLabel), findsOneWidget);
      expect(find.text(retryStartupLabel), findsOneWidget);
    }
  });

  testWidgets('test_other_device_data_page_property_never_shown_for_others', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97532);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String message = randomWordPhrase(random);
      final Object problem = pickOne(random, <Object>[
        PeopleFacingRefusal(message),
        DeviceToPairAgain(message),
        AppServerUnreachable(message),
        StateError(message),
      ]);

      await pumpRandomGateFailingWith(tester, random, problem);

      expect(find.text(otherDeviceDataTitle), findsNothing);
      expect(find.text(pairThisDeviceLabel), findsNothing);
    }
  });

  testWidgets('test_other_device_data_page_property_each_press_starts_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97533);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await pumpRandomGateFailingWith(
        tester,
        random,
        DataOfAnotherDevice(randomWordPhrase(random)),
      );
      final bool isPairing = random.nextBool();

      await tester.tap(
        find.text(isPairing ? pairThisDeviceLabel : retryStartupLabel),
      );
      await tester.pump();

      expect(starts.settingDataAsideStarts, hasLength(isPairing ? 1 : 0));
      expect(starts.appStarts, hasLength(isPairing ? 1 : 2));
      expect(starts.newDeviceStarts, isEmpty);
    }
  });
}
