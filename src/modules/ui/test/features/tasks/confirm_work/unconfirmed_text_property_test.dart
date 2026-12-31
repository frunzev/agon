import 'dart:math';

import 'package:agent_orchestration/features/tasks/confirm_work/api.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _mostLines = 6;

void main() {
  test('test_indent_later_lines_property_only_the_first_line_starts_a_'
      'field', () {
    final Random random = seededRandom(720104);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> lines = <String>[
        for (int j = 0; j < 1 + random.nextInt(_mostLines); j += 1)
          randomWordPhrase(random),
      ];

      final List<String> shown = indentLaterLines(lines.join('\n'))
          .split('\n');

      expect(shown.first, lines.first);
      expect(shown, hasLength(lines.length));
      for (int j = 1; j < lines.length; j += 1) {
        expect(shown[j], startsWith(' '));
        expect(shown[j], endsWith(lines[j]));
      }
    }
  });
}
