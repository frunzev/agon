import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../../shared/data/rules/support/random_progress_runs.dart';
import '../../../../support/random_inputs.dart';

Run randomRunWithSteps(Random random) {
  final List<RunStep> steps = randomProgressSteps(random);
  if (steps.isEmpty) {
    return randomRunWithSteps(random);
  }
  return buildProgressRun(
    random,
    status: pickOne(random, RunStatus.values),
    steps: steps,
  );
}
