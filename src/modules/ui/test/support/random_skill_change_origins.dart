import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/skill_change.dart';

import 'random_inputs.dart';

const int _runNumberSpan = 1000;

SkillChangeOrigin randomSkillChangeOrigin(Random random) {
  final RunId runId = RunId('run-${random.nextInt(_runNumberSpan)}');
  return pickOne(random, <SkillChangeOrigin>[
    const PersonEdit(),
    ApprovedAgentRun(runId),
    AutomaticAgentRun(runId),
  ]);
}
