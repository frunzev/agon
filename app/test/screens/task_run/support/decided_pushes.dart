import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';

import '../../../support/random_inputs.dart';
import 'random_shown_runs.dart';

ApprovalRequest buildDecidedPush(
  Random random, {
  required Run run,
  required String repository,
  required String branch,
  required int index,
}) {
  return ApprovalRequest(
    id: ApprovalId('push-$index'),
    runId: run.id,
    action: PushCommitsAction(
      repository: repository,
      branch: branch,
      commits: <String>['commit $index'],
    ),
    requestedBy: pickOne(random, shownRunners),
    requestedAt: galleryNow,
    decision: SignedDecision(
      decision: pickOne(random, ApprovalDecision.values),
      signature: const <int>[0],
    ),
  );
}
