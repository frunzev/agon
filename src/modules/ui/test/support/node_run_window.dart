import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/data/fakes/support/workspace_work_rig.dart';
import '../shared/data/node_backed/support/run_in_one_workspace.dart';
import 'app_harness.dart';
import 'fakes/gallery_dependencies.dart';
import 'fixed_clock.dart';
import 'recording_native_windows.dart';
import 'run_window_harness.dart';

const Duration _oneLivePoll = Duration(hours: 1);
const node.AreaChanged _tasksChanged = node.AreaChanged(
  area: node.ChangeArea.tasks,
);

AppDependencies joinRigToGallery(WorkspaceWorkRig rig) {
  return replaceRepositories(
    buildGalleryDependencies(),
    clock: FixedClock(workRigMoment),
    taskRepository: rig.nodeTasks,
    jobRepository: rig.nodeJobs,
    projectRepository: rig.fakeProjects,
    workspaceRepository: rig.workspaces,
  );
}

Future<RunInOneWorkspace> openNodeRunWindow(
  WidgetTester tester,
  Random random,
) async {
  final RunInOneWorkspace? started = await tester.runAsync(
    () => startRunInOneWorkspace(random),
  );
  final WorkspaceWorkRig rig = started!.rig;
  await pumpRunWindow(
    tester,
    runId: started.run.id,
    dependencies: joinRigToGallery(rig),
    onTopSwitch: RecordingOnTopSwitch(),
  );
  expect(find.text(started.task.title), findsOneWidget);
  return started;
}

Future<void> openWorkspaceInAnotherWindow(
  WidgetTester tester,
  WorkspaceWorkRig rig,
  WorkspaceId workspaceId,
) async {
  await tester.runAsync(() => _switchAndLoad(rig, workspaceId));
  await pumpFrames(tester);
}

Future<void> _switchAndLoad(
  WorkspaceWorkRig rig,
  WorkspaceId workspaceId,
) async {
  await rig.workspaces.switchWorkspace(workspaceId);
  await pumpEventQueue();
}

Future<void> deleteTaskOnAnotherDevice(
  WidgetTester tester,
  RunInOneWorkspace started,
) async {
  started.rig.simulated.work.tasks.remove(started.task.id.value);
  await tester.runAsync(
    () => started.rig.nodeTasks.applyChange(_tasksChanged),
  );
  await pumpFrames(tester);
}

Future<void> closeNodeRunWindow(
  WidgetTester tester,
  WorkspaceWorkRig rig,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pump(_oneLivePoll);
  await tester.runAsync(() => closeWorkspaceWorkRig(rig));
}
