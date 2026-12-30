import 'dart:math';

import 'package:agent_orchestration/shared/presentation/joined_names.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

const int _mostNames = 6;

void main() {
  test('test_join_names_property_keeps_every_name_in_order', () {
    final Random random = seededRandom(1810111);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> names = <String>[
        for (int j = 0; j < random.nextInt(_mostNames); j += 1)
          'pc-${random.nextInt(1000)}',
      ];

      final String joined = joinNames(names);

      final List<String> parted = joined.isEmpty
          ? const <String>[]
          : joined.split(RegExp(', | and '));
      expect(parted, names);
      final int lastJoints = ' and '.allMatches(joined).length;
      expect(lastJoints, names.length > 1 ? 1 : 0);
    }
  });
}
