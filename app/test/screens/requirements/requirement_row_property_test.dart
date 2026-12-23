import 'dart:math';

import 'package:agent_orchestration/screens/requirements/requirement_row.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const int _largestCount = 1000;

void main() {
  test('test_describe_tests_property_tells_the_count_in_one_or_many', () {
    final Random random = seededRandom(731001);
    final List<int> counts = <int>[
      0,
      1,
      for (int i = 0; i < propertyIterations; i += 1)
        random.nextInt(_largestCount),
    ];

    for (final int count in counts) {
      final String text = describeTests(count);

      expect(text, startsWith('$count test'));
      expect(text.endsWith('s'), count != 1);
    }
  });

  test('test_describe_checks_property_tells_the_count_only_when_checked', () {
    final Random random = seededRandom(731002);
    final List<int> counts = <int>[
      0,
      for (int i = 0; i < propertyIterations; i += 1)
        random.nextInt(_largestCount),
    ];

    for (final int count in counts) {
      final String text = describeChecks(count);

      expect(text.startsWith('not'), count == 0);
      expect(text.endsWith('$count'), count != 0);
    }
  });
}
