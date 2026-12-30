import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import '../../../../support/random_inputs.dart';
import '../../../../support/sample_records.dart';
import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_typed_values.dart';
import 'domain_model_properties.dart';

ModelFieldValues randomTaskDraftFields(Random random) {
  return <Object?>[
    randomHostileText(random),
    randomHostileText(random),
    randomProjectId(random),
    randomTaskDoer(random),
    randomRunnerTarget(random),
    pickOne(random, AgentPlace.values),
    randomSkillIds(random),
    random.nextBool(),
    randomInheritableApprovalPolicy(random),
  ];
}

ModelFieldValues readTaskDraftFields(TaskDraft draft) {
  return <Object?>[
    draft.title,
    draft.details,
    draft.projectId,
    draft.doer,
    draft.runsOn,
    draft.agentPlace,
    draft.skills,
    draft.usesAutomaticSkills,
    draft.approvalPolicy,
  ];
}
