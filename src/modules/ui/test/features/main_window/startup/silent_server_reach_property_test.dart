import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/network_reach_switch.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_windows.dart';
import '../settings/support/saved_switch_harness.dart';
import 'support/failing_startup_gate.dart';
import 'support/old_copy_answers.dart';
import 'support/pending_app_starts.dart';
import 'support/random_old_copies.dart';

void main() {
  testWidgets('test_build_unreachable_page_property_can_reach_other_'
      'networks', (WidgetTester tester) async {
    final Random random = seededRandom(1811701);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PendingAppStarts starts = PendingAppStarts();
      starts.networkReach.savedReach = pickOne(random, NetworkReach.values);
      await pumpGateFailingWith(
        tester,
        size: randomPhoneOrDesktopWindowSize(random),
        starts: starts,
        problem: AppServerUnreachable(randomWordPhrase(random)),
      );
      if (random.nextBool()) {
        await answerOldCopySearch(tester, starts, randomOldCopy(random));
      }
      await pumpFrames(tester);
      final NetworkReach before = starts.networkReach.savedReach;
      final bool isOn = readSwitch(tester, connectAcrossNetworksLabel).value;
      expect(isOn, before == NetworkReach.anyNetwork);

      await tapSwitch(tester, connectAcrossNetworksLabel);

      expect(starts.networkReach.savedReach, isNot(before));
      expect(tester.takeException(), isNull);
    }
  });
}
