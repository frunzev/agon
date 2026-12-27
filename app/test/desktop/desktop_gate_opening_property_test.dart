import 'dart:math';

import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/desktop/desktop_gate.dart';
import 'package:agent_orchestration/desktop/desktop_gate_opening.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/memory_secret_store.dart';
import '../support/random_inputs.dart';
import 'support/pretend_computer.dart';

void main() {
  test('test_open_desktop_gate_property_only_a_computer_gets_one', () async {
    final Random random = seededRandom(7501);
    for (int i = 0; i < propertyIterations; i += 1) {
      final MemorySecretStore secrets = MemorySecretStore();
      final bool isAllowed = random.nextBool();
      secrets.secrets[desktopControlSecretName] = isAllowed
          ? allowedSecret
          : randomText(random);

      final DesktopGate? gate = await openDesktopGate(
        computer: PretendComputer(),
        secrets: secrets,
      );

      expect(gate!.control.isAllowed, isAllowed);
      expect(await openDesktopGate(computer: null, secrets: secrets), isNull);
    }
  });
}
