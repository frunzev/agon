import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/failing_startup_gate.dart';
import 'support/old_copy_answers.dart';
import 'support/pending_app_starts.dart';
import 'support/random_old_copies.dart';

const int _mostRefusals = 3;

Future<PendingAppStarts> _pumpRandomSilentServer(
  WidgetTester tester,
  Random random,
) async {
  final PendingAppStarts starts = await pumpRandomGateFailingWith(
    tester,
    random,
    AppServerUnreachable(randomWordPhrase(random)),
  );
  if (random.nextBool()) {
    await answerOldCopySearch(tester, starts, randomOldCopy(random));
  }
  return starts;
}

void main() {
  testWidgets('test_build_unreachable_page_property_a_revoked_device_can_'
      'pair_again', (WidgetTester tester) async {
    final Random random = seededRandom(1811711);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = await _pumpRandomSilentServer(
        tester,
        random,
      );
      expect(find.textContaining(revokedDeviceHint), findsOneWidget);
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

      expect(tester.takeException(), isNull);
      expect(starts.newDeviceStarts, hasLength(1));
    }
  });
}
