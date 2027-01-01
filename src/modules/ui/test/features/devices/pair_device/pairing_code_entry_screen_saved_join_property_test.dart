import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/pairing_code_entry_screen.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import 'pairing_code_entry_probe.dart';

PairingCodeEntryProbe _randomContinuingProbe(Random random) {
  return PairingCodeEntryProbe(
    random,
    offersScanning: random.nextBool(),
    offersHosting: random.nextBool(),
    continuesSavedJoin: true,
  );
}

void main() {
  testWidgets('test_continue_saved_join_property_the_approval_ends_the_'
      'setup', (WidgetTester tester) async {
    final Random random = seededRandom(20270111);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingCodeEntryProbe probe = _randomContinuingProbe(random);
      await pumpPairingCodeEntry(tester, random, probe);
      expect(find.text(continuingJoinText), findsOneWidget);

      probe.repository.savedJoin.complete(probe.savedOutcome);
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(probe.repository.continuedJoins, 1);
      expect(probe.navigation.currentRoute, isA<PairingDoneRoute>());
    }
  });

  testWidgets('test_continue_saved_join_property_a_new_code_is_taken_while_'
      'it_waits', (WidgetTester tester) async {
    final Random random = seededRandom(20270112);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingCodeEntryProbe probe = _randomContinuingProbe(random);
      await pumpPairingCodeEntry(tester, random, probe);
      final String code = randomValidPairingCode(random);
      await enterFieldText(tester, label: pairingCodeLabel, text: code);

      await tapVisible(tester, findPairingButton(probe.pairLabel));
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(probe.repository.joinedCodes, <String>[code]);
      expect(probe.navigation.currentRoute, isA<PairingDoneRoute>());
    }
  });

  testWidgets('test_continue_saved_join_property_an_ended_join_says_why_and_'
      'asks_for_a_code', (WidgetTester tester) async {
    final Random random = seededRandom(20270113);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PairingCodeEntryProbe probe = _randomContinuingProbe(random);
      await pumpPairingCodeEntry(tester, random, probe);
      final String reason = 'Ended because of ${random.nextInt(1000)}';
      final bool isRefused = random.nextBool();

      if (isRefused) {
        probe.repository.savedJoin.completeError(PeopleFacingRefusal(reason));
      } else {
        probe.repository.savedJoin.complete(null);
      }
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(find.text(continuingJoinText), findsNothing);
      expect(find.text(reason), isRefused ? findsOneWidget : findsNothing);
      expect(probe.navigation.currentRoute, isA<PairingCodeEntryRoute>());
    }
  });
}
