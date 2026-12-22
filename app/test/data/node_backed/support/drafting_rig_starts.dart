import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/models/workflow_draft.dart';

import '../../../support/random_inputs.dart';
import 'drafting_rig.dart';

const int _pollsOfALongDraft = 1000000;
const int _largestShortPolls = 4;
const Duration _pausingPollInterval = Duration(milliseconds: 30);

typedef StreamingDraft = ({
  DraftingRig rig,
  WorkflowDraft draft,
  List<WorkflowDraftProgress> received,
  Future<void> streaming,
});

typedef RestartedDraft = ({
  DraftingRig rig,
  WorkflowDraft draft,
  Object? firstProblem,
  List<WorkflowDraftProgress> second,
  Future<void> secondStreaming,
});

WorkflowDraft randomWorkflowDraft(Random random) {
  return WorkflowDraft(description: 'Draft ${randomWordPhrase(random)}x');
}

DraftingRig buildLongDraftingRig() {
  return DraftingRig(
    pollsBeforeDraftIsDone: _pollsOfALongDraft,
    pollInterval: Duration.zero,
  );
}

DraftingRig buildShortDraftingRig(Random random) {
  return DraftingRig(
    pollsBeforeDraftIsDone: random.nextInt(_largestShortPolls),
    pollInterval: Duration.zero,
  );
}

StreamingDraft startStreamingALongDraft(Random random) {
  final DraftingRig rig = buildLongDraftingRig();
  final WorkflowDraft draft = randomWorkflowDraft(random);
  final List<WorkflowDraftProgress> received = <WorkflowDraftProgress>[];
  final Future<void> streaming = rig.streamDraft(draft).forEach(received.add);
  return (rig: rig, draft: draft, received: received, streaming: streaming);
}

Future<RestartedDraft> stopAndRestartDraft(
  Random random, {
  required int largestProgressBeforeStop,
}) async {
  final DraftingRig rig = DraftingRig(
    pollsBeforeDraftIsDone: _pollsOfALongDraft,
    pollInterval: _pausingPollInterval,
  );
  final WorkflowDraft draft = randomWorkflowDraft(random);
  final List<WorkflowDraftProgress> first = <WorkflowDraftProgress>[];
  final Completer<Object?> firstEnd = Completer<Object?>();
  rig
      .streamDraft(draft)
      .listen(
        first.add,
        onError: firstEnd.complete,
        onDone: () => firstEnd.complete(null),
      );
  final int progressBeforeStop = 1 + random.nextInt(largestProgressBeforeStop);
  await waitForDraftProgress(first, progressBeforeStop);
  await rig.drafting.stopDrafting(draft);

  final List<WorkflowDraftProgress> second = <WorkflowDraftProgress>[];
  final Future<void> secondStreaming = rig
      .streamDraft(draft)
      .forEach(second.add);
  final Object? firstProblem = await firstEnd.future;
  return (
    rig: rig,
    draft: draft,
    firstProblem: firstProblem,
    second: second,
    secondStreaming: secondStreaming,
  );
}
