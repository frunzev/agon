import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/startup/node_stop_logging.dart';

import '../bridge/support/hostile_texts.dart';
import '../support/random_inputs.dart';

void main() {
  test('test_log_node_stop_problem_property_never_throws', () {
    final Random random = seededRandom(97301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = randomHostileText(random);
      final Object problem = random.nextBool()
          ? StateError(text)
          : FormatException(text);

      expect(
        () => logNodeStopProblem(problem, StackTrace.current),
        returnsNormally,
      );
    }
  });
}
