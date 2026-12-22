import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_records.dart';
import '../../fakes/support/startable_drafts.dart';

const int _largestRunNumber = 500;

Task randomTaskWithDoer(Random random, TaskDoer doer) {
  return Task.fromDraft(
    id: TaskId('task-${randomText(random)}'),
    draft: replaceDraftDoer(randomTaskDraft(random), doer),
    schedule: random.nextBool() ? randomJobSchedule(random) : null,
    status: TaskStatus.toDo,
    createdAt: randomUtcMoment(random),
  );
}

Run createRandomRunOfTask(
  Random random, {
  required Task task,
  required Workflow? workflow,
}) {
  return createRun(
    runId: RunId('run-${randomText(random)}'),
    task: task,
    workflow: workflow,
    number: 1 + random.nextInt(_largestRunNumber),
    startedBy: GalleryDeviceIds.airLaptop,
    at: randomUtcMoment(random),
  );
}
