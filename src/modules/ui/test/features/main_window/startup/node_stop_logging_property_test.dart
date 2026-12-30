import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/node_stop_logging.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';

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
