import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../pairing_code_entry_probe.dart';

typedef PumpedPairingCodeEntryCheck = void Function(
  WidgetTester tester,
  PairingCodeEntryProbe probe,
);

Future<void> checkEachPumpedPairingCodeEntry(
  WidgetTester tester,
  Random random,
  PumpedPairingCodeEntryCheck check,
) async {
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final PairingCodeEntryProbe probe = randomPairingCodeEntryProbe(random);
    await pumpPairingCodeEntry(tester, random, probe);

    expect(tester.takeException(), isNull);
    check(tester, probe);
  }
}
