import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/recording_runner_presence.dart';
import 'start_at_login_harness.dart';

typedef CountedStartAtLogin = ({
  CountingChoiceStore store,
  RunnerPresence presence,
  double width,
});

Future<CountedStartAtLogin> pumpStartAtLoginOverRandomStore(
  WidgetTester tester,
  Random random,
) {
  final CountingChoiceStore store = CountingChoiceStore(
    isStartAtLoginChosen: random.nextBool(),
  );
  return _pumpStartAtLoginOverStore(tester, random, store);
}

Future<CountedStartAtLogin> pumpStartAtLoginOverHeldStore(
  WidgetTester tester,
  Random random,
) {
  final CountingChoiceStore store = CountingChoiceStore(
    isStartAtLoginChosen: random.nextBool(),
  )..heldRead = Completer<void>();
  return _pumpStartAtLoginOverStore(tester, random, store);
}

Future<CountedStartAtLogin> _pumpStartAtLoginOverStore(
  WidgetTester tester,
  Random random,
  CountingChoiceStore store,
) async {
  final RunnerPresence presence = buildPresence(
    loginItem: RecordingLoginItem(),
    store: store,
  );
  final double width = randomStartAtLoginWidth(random);
  await pumpStartAtLogin(tester, width: width, presence: presence);
  return (store: store, presence: presence, width: width);
}
