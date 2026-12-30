import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_worker.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_item_arguments.dart';
import '../../../support/random_inputs.dart';
import 'support/agon_command_runs.dart';
import 'support/agon_worker_rig.dart';

const int _workspaceIterations = 6;
const String _openWorkspaceCommand = 'open_workspace';
const Duration _whileTyping = Duration(milliseconds: 100);

JsonObject _projectIn(AgonWorkerRig rig, String name, String workspaceId) {
  return <String, Object?>{
    ...buildAgonItemArguments(
      kind: AgonItemKind.project,
      title: name,
      dependencies: rig.dependencies,
    ),
    'workspace_id': workspaceId,
  };
}

List<String> _listProjectNames(AgonWorkerRig rig, WorkspaceId workspaceId) {
  final List<Project> projects = rig.dependencies.projectRepository
      .listProjects(workspaceId);
  return projects.map((Project project) => project.name).toList();
}

void main() {
  testWidgets('test_open_workspace_property_the_named_one_is_open', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90311);
    final AgonWorkerRig rig = AgonWorkerRig();
    final WorkspaceRepository workspaces =
        rig.dependencies.workspaceRepository;
    for (int i = 0; i < _workspaceIterations; i += 1) {
      await workspaces.createWorkspace(name: 'team-$i');
      final Workspace named = pickOne(random, workspaces.listWorkspaces());

      final AgonResult opened = await rig.carryOut(
        tester,
        _openWorkspaceCommand,
        <String, Object?>{'workspace_id': named.id.value},
      );

      expect(opened.problem, isNull);
      expect(workspaces.currentWorkspace().id, named.id);
    }
  });

  testWidgets('test_open_workspace_property_a_foreign_one_stays_closed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90312);
    for (int i = 0; i < _workspaceIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final WorkspaceRepository workspaces =
          rig.dependencies.workspaceRepository;
      final WorkspaceId openId = workspaces.currentWorkspace().id;
      final String foreignId = 'foreign ${randomText(random)}';

      final AgonResult opened = await rig.carryOut(
        tester,
        _openWorkspaceCommand,
        <String, Object?>{'workspace_id': foreignId},
      );
      final AgonResult saved = await rig.carryOut(
        tester,
        'create_project',
        _projectIn(rig, 'stray-$i', foreignId),
      );

      expect(opened.problem, 'The workspace was not found');
      expect(saved.problem, opened.problem);
      expect(workspaces.currentWorkspace().id, openId);
      expect(_listProjectNames(rig, openId), isNot(contains('stray-$i')));
    }
  });

  testWidgets('test_write_item_property_items_go_into_their_workspace', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _workspaceIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final WorkspaceRepository workspaces =
          rig.dependencies.workspaceRepository;
      final WorkspaceId openId = workspaces.currentWorkspace().id;
      final Workspace other = await workspaces.createWorkspace(
        name: 'team-$i',
      );

      final AgonResult saved = await rig.carryOut(
        tester,
        'create_project',
        _projectIn(rig, 'api-$i', other.id.value),
      );

      expect(saved.problem, isNull);
      expect(_listProjectNames(rig, other.id), contains('api-$i'));
      expect(_listProjectNames(rig, openId), isNot(contains('api-$i')));
      expect(workspaces.currentWorkspace().id, other.id);
    }
  });

  testWidgets('test_write_item_property_a_switch_while_typing_moves_nothing', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _workspaceIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final WorkspaceRepository workspaces =
          rig.dependencies.workspaceRepository;
      final WorkspaceId namedId = workspaces.currentWorkspace().id;
      final Workspace other = await workspaces.createWorkspace(
        name: 'team-$i',
      );
      final Future<AgonResult> work = rig.worker.carryOut(
        AgonAction(
          name: 'create_project',
          arguments: _projectIn(rig, 'api-$i', namedId.value),
        ),
        AgonPermission.everything,
      );
      await tester.pump(_whileTyping);

      await workspaces.switchWorkspace(other.id);
      final AgonResult saved = await finishWhilePumping(tester, work);

      expect(saved.problem, isNull);
      expect(_listProjectNames(rig, namedId), contains('api-$i'));
      expect(_listProjectNames(rig, other.id), isNot(contains('api-$i')));
    }
  });

  testWidgets('test_write_to_task_agent_property_opens_its_workspace', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _workspaceIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final WorkspaceRepository workspaces =
          rig.dependencies.workspaceRepository;
      final WorkspaceId taskWorkspaceId = workspaces.currentWorkspace().id;
      final AgonItem task = await saveAgonItem(
        kind: AgonItemKind.task,
        title: 'Fix login $i',
        dependencies: rig.dependencies,
      );
      final Run run = await rig.dependencies.taskRepository.startTask(
        TaskId(task.id),
      );
      final Workspace other = await workspaces.createWorkspace(
        name: 'team-$i',
      );
      await workspaces.switchWorkspace(other.id);
      final JsonObject message = <String, Object?>{
        'run_id': run.id.value,
        'text': 'use OAuth',
      };

      final AgonResult misplaced = await rig.carryOut(
        tester,
        'send_chat_message',
        <String, Object?>{...message, 'workspace_id': other.id.value},
      );
      expect(misplaced.problem, 'The task was not found');
      expect(rig.askedRunIds, isEmpty);

      final AgonResult sent = await rig.carryOut(
        tester,
        'send_chat_message',
        <String, Object?>{...message, 'workspace_id': taskWorkspaceId.value},
      );
      expect(sent.problem, isNull);
      expect(rig.askedRunIds, <RunId>[run.id]);
      expect(workspaces.currentWorkspace().id, taskWorkspaceId);
    }
  });
}
