import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/agent_login_inputs.dart';

const String _typePrefix = 'test_fake_agent_login_repository';
const int _longestSequence = 8;

enum _StatusStep { saveKey, forget }

Future<void> _runStatusStep(
  Random random,
  CountedRepository counted,
  _StatusStep step,
) async {
  switch (step) {
    case _StatusStep.saveKey:
      await counted.repository.saveApiKey(randomValidApiKey(random));
    case _StatusStep.forget:
      await counted.repository.forgetCredential();
  }
}

void main() {
  test('${_typePrefix}_save_api_key_property_unknown_status_stays_'
      'unknown', () async {
    final Random random = seededRandom(66601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedRepository counted = buildCountedRepository(null);

      await counted.repository.saveApiKey(randomValidApiKey(random));

      expect(counted.repository.findStatus(), isNull);
      expect(counted.notifications.count, 1);
    }
  });

  test('${_typePrefix}_forget_credential_property_unknown_status_stays_'
      'unknown', () async {
    final Random random = seededRandom(66602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedRepository counted = buildCountedRepository(null);
      final int forgettings = 1 + random.nextInt(_longestSequence);

      for (int forgetting = 0; forgetting < forgettings; forgetting += 1) {
        await counted.repository.forgetCredential();
      }

      expect(counted.repository.findStatus(), isNull);
      expect(counted.notifications.count, forgettings);
    }
  });

  test('test_keep_container_credential_property_unknown_status_stays_'
      'unknown_after_any_changes', () async {
    final Random random = seededRandom(66604);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CountedRepository counted = buildCountedRepository(null);
      final int stepCount = random.nextInt(_longestSequence);

      for (int step = 0; step < stepCount; step += 1) {
        await _runStatusStep(
          random,
          counted,
          pickOne(random, _StatusStep.values),
        );
        expect(counted.repository.findStatus(), isNull);
      }
    }
  });
}
