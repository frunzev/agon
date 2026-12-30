import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_progress_runs.dart';
import 'support/schedule_scope_run_tables.dart';

void main() {
  test('test_is_run_active_property_matches_the_shared_run_statuses', () {
    final Random random = seededRandom(88801);

    for (final SharedRunStatusCase sharedCase in readSharedRunStatusCases()) {
      final Run run = buildProgressRun(
        random,
        status: sharedCase.status,
        steps: randomProgressSteps(random),
      );

      expect(isRunActive(run), !sharedCase.isFinished, reason: '$sharedCase');
    }
  });
}
