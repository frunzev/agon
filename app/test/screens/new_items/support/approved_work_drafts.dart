import 'dart:math';

import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/task.dart';

import '../../../support/random_inputs.dart';
import '../work_draft_support.dart';

typedef ApprovedWorkDraft = ({
  DraftKind kind,
  DraftedWork work,
  ApprovalScene scene,
  Task created,
});

typedef ApprovedWorkDraftCheck = void Function(ApprovedWorkDraft approved);

Future<void> checkEachApprovedScheduledWork(
  Random random,
  ApprovedWorkDraftCheck check,
) async {
  for (int i = 0; i < propertyIterations ~/ 4; i += 1) {
    final DraftKind kind = pickOne(random, workDraftKinds);
    final DraftedWork work = randomScheduledWork(random);
    final ApprovalScene scene = setUpWorkApproval(kind);

    await scene.review.approve(work);

    final Task created = findOnlyNewWork(scene.dependencies, scene.idsBefore);
    check((kind: kind, work: work, scene: scene, created: created));
  }
}
