import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/recording_runner_presence.dart';
import 'start_at_login_harness.dart';

Future<void> finishHeldStartAtLoginChange(
  WidgetTester tester,
  HeldLoginItem loginItem,
) async {
  loginItem.releaseCalls();
  await pumpFrames(tester);
}

Future<RecordedRunnerPresence> pumpRecordedStartAtLoginSection(
  WidgetTester tester,
  Random random, {
  required bool isChosen,
}) async {
  final RecordedRunnerPresence recorded = RecordedRunnerPresence(
    isStartAtLoginChosen: isChosen,
  );
  recorded.loginItem.isRegistered = isChosen;
  await pumpStartAtLogin(
    tester,
    width: randomStartAtLoginWidth(random),
    presence: recorded.presence,
  );
  return recorded;
}
