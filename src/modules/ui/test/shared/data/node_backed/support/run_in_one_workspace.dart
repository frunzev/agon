import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../fakes/support/workspace_work_rig.dart';
import 'simulated_work_node.dart';
import 'small_task_drafts.dart';

const int _largestTaskNumber = 1000;
const Map<String, Object?> _runningStep = <String, Object?>{
  'name': 'build',
  'agent_id': null,
  'runner': null,
  'status': 'running',
  'started_at': simulatedMoment,
  'finished_at': null,
  'result': null,
  'outcome': null,
  'loop_source': null,
  'earlier_rounds': <Object?>[],
  'slash_commands': <Object?>[],
};

typedef RunInOneWorkspace = ({
  WorkspaceWorkRig rig,
  Task task,
  Run run,
  WorkspaceId workspaceId,
  WorkspaceId otherWorkspaceId,
});

Future<RunInOneWorkspace> startRunInOneWorkspace(Random random) async {
  final WorkspaceWorkRig rig = await buildWorkspaceWorkRig(random);
  final Project project = pickOne(random, rig.projects);
  final Workspace other = await rig.workspaces.createWorkspace(
    name: 'other-team',
  );
  await rig.workspaces.switchWorkspace(project.workspaceId);
  await pumpEventQueue();

  final Task task = await rig.nodeTasks.createTask(
    buildSmallTaskDraft(
      projectId: project.id,
      title: 'Ship build ${random.nextInt(_largestTaskNumber)}',
    ),
  );
  final Run queued = await rig.nodeTasks.startTask(task.id);
  final WireRecord wireRun = rig.simulated.work.runs[queued.id.value]!;
  wireRun['steps'] = <Object?>[_runningStep];
  final Run run = await rig.nodeTasks.refreshRun(queued.id);

  return (
    rig: rig,
    task: task,
    run: run,
    workspaceId: project.workspaceId,
    otherWorkspaceId: other.id,
  );
}
