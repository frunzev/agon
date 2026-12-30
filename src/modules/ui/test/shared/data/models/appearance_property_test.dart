import 'dart:math';

import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

void main() {
  test('test_decode_property_reads_back_only_known_wire_names', () {
    final Random random = seededRandom(88221);
    final Set<String> wireNames = <String>{};

    for (final Appearance appearance in Appearance.values) {
      expect(Appearance.decode(appearance.wireName), appearance);
      wireNames.add(appearance.wireName);
    }
    expect(wireNames, hasLength(Appearance.values.length));

    for (int i = 0; i < propertyIterations; i += 1) {
      final String unknownName = 'unknown ${randomText(random)}';
      final Object? otherKind = pickOne(random, <Object?>[
        null,
        i,
        <int>[i],
      ]);

      expect(() => Appearance.decode(unknownName), throwsFormatException);
      expect(() => Appearance.decode(otherKind), throwsFormatException);
    }
  });
}
