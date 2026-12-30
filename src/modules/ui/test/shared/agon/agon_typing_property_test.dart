import 'dart:math';

import 'package:agent_orchestration/shared/agon/agon_typing.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const Duration _shortest = Duration(milliseconds: 250);
const Duration _longest = Duration(milliseconds: 2500);
const int _longestText = 400;

void main() {
  test('test_measure_typing_property_stays_in_bounds_and_grows', () {
    final Random random = seededRandom(90101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String shorter = 'a' * random.nextInt(_longestText);
      final String longer = '$shorter${'b' * random.nextInt(_longestText)}';
      final Duration shorterTyping = measureTyping(shorter);
      final Duration longerTyping = measureTyping(longer);

      expect(shorterTyping, greaterThanOrEqualTo(_shortest));
      expect(longerTyping, lessThanOrEqualTo(_longest));
      expect(shorterTyping, lessThanOrEqualTo(longerTyping));
    }
  });
}
