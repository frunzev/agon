import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';

import 'random_progress_runs.dart';

typedef NamedStep = ({Run run, String stepName});

NamedStep randomNamedProgressStep(Random random) {
  final Run run = randomProgressRun(random);
  final String stepName = randomStepNameOf(random, run);
  return (run: run, stepName: stepName);
}

NamedStep randomNamedActiveStep(Random random) {
  final Run run = randomActiveRun(random);
  final String stepName = randomStepNameOf(random, run);
  return (run: run, stepName: stepName);
}
