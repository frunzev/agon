import 'dart:math';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/random_inputs.dart';
import 'support/agon_command_runs.dart';
import 'support/agon_worker_rig.dart';

const int _journeyIterations = 4;

JsonObject _changeArguments(
  AgonWorkerRig rig,
  AgonItem item,
  String nextTitle,
) {
  final JsonObject fields = buildAgonItemArguments(
    kind: item.kind,
    title: nextTitle,
    dependencies: rig.dependencies,
  );
  return switch (item.kind) {
    AgonItemKind.project => <String, Object?>{
      'project_id': item.id,
      'repository': <String, Object?>{
        'address': describeRepositoryOf(nextTitle),
        'default_branch': 'main',
        'agent_access': 'read_only',
      },
    },
    AgonItemKind.workflow => <String, Object?>{
      'workflow': <String, Object?>{...fields, 'id': item.id},
    },
    AgonItemKind.task ||
    AgonItemKind.job ||
    AgonItemKind.skill ||
    AgonItemKind.rule => <String, Object?>{
      ...fields,
      nameIdField(item.kind): item.id,
    },
  };
}

String _nameChange(AgonItemKind kind) {
  return switch (kind) {
    AgonItemKind.project => 'create_repository',
    AgonItemKind.workflow => 'save_workflow',
    AgonItemKind.task ||
    AgonItemKind.job ||
    AgonItemKind.skill ||
    AgonItemKind.rule => 'update_${kind.wireName}',
  };
}

void _expectItemPage(AgonWorkerRig rig, AgonResult result, String reason) {
  expect(result.problem, isNull, reason: reason);
  expect(
    rig.navigation.currentRoute,
    findAgonItemPage(item: result.item!, dependencies: rig.dependencies),
    reason: reason,
  );
  expect(rig.dependencies.agonStage.work, isNull, reason: reason);
}

void main() {
  testWidgets('test_carry_out_property_items_open_change_and_go', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90301);
    for (final AgonItemKind kind in AgonItemKind.values) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final AgonResult created = await rig.carryOut(
        tester,
        'create_${kind.wireName}',
        buildAgonItemArguments(
          kind: kind,
          title: 'item-${random.nextInt(1000)}',
          dependencies: rig.dependencies,
        ),
      );
      _expectItemPage(rig, created, 'create ${kind.wireName}');

      final AgonResult changed = await rig.carryOut(
        tester,
        _nameChange(kind),
        _changeArguments(rig, created.item!, 'next-${random.nextInt(1000)}'),
      );
      _expectItemPage(rig, changed, 'change ${kind.wireName}');
      expect(changed.item!.id, created.item!.id);

      final AgonResult removed = await rig.carryOut(
        tester,
        'delete_${kind.wireName}',
        <String, Object?>{nameIdField(kind): created.item!.id},
      );
      expect(removed.problem, isNull, reason: kind.wireName);
      expect(rig.navigation.currentRoute, SectionRoute(kind.section));
    }
  });

  testWidgets('test_carry_out_property_a_removed_repo_is_gone', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90302);
    for (int i = 0; i < _journeyIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final AgonItem project = await saveAgonItem(
        kind: AgonItemKind.project,
        title: 'item-${random.nextInt(1000)}',
        dependencies: rig.dependencies,
      );

      final AgonResult removed = await rig.carryOut(
        tester,
        'remove_repository',
        <String, Object?>{
          'project_id': project.id,
          'address': describeRepositoryOf(project.title),
        },
      );

      _expectItemPage(rig, removed, project.title);
      expect(
        rig.dependencies.projectRepository
            .findProject(ProjectId(project.id))
            .repositories,
        isEmpty,
      );
    }
  });

  testWidgets('test_carry_out_property_started_and_stopped_runs_are_shown', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90303);
    for (int i = 0; i < _journeyIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final AgonItem task = await saveAgonItem(
        kind: AgonItemKind.task,
        title: 'Item ${random.nextInt(1000)}',
        dependencies: rig.dependencies,
      );

      final AgonResult started = await rig.carryOut(
        tester,
        'start_task',
        <String, Object?>{'task_id': task.id},
      );

      final JsonObject reply = decodeObject(started.reply);
      final RunId runId = RunId(reply['run_id']! as String);
      final Run run = rig.dependencies.taskRepository.findRun(runId);
      expect(run.taskId, TaskId(task.id));
      expect(rig.navigation.currentRoute, TaskRunRoute(runId));

      rig.navigation.openSection(agonRigStart);
      await rig.carryOut(tester, 'cancel_run', <String, Object?>{
        'run_id': runId.value,
      });

      final Run stopped = rig.dependencies.taskRepository.findRun(runId);
      expect(stopped.status, RunStatus.cancelled);
      expect(rig.navigation.currentRoute, TaskRunRoute(runId));
    }
  });

  testWidgets('test_create_task_property_starts_only_when_told_now', (
    WidgetTester tester,
  ) async {
    for (final String start in <String>['now', 'later']) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final AgonResult created = await rig.carryOut(
        tester,
        'create_task',
        <String, Object?>{
          ...buildAgonItemArguments(
            kind: AgonItemKind.task,
            title: 'Fix login',
            dependencies: rig.dependencies,
          ),
          'start': start,
        },
      );

      final List<Run> runs = rig.dependencies.taskRepository.listRuns(
        TaskId(created.item!.id),
      );
      expect(runs, hasLength(start == 'now' ? 1 : 0), reason: start);
    }
  });

  testWidgets('test_carry_out_property_change_replies_are_reported', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90304);
    for (int i = 0; i < _journeyIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final String name = 'team-${random.nextInt(1000)}';

      final AgonResult result = await rig.carryOut(
        tester,
        'create_workspace',
        <String, Object?>{'name': name},
      );

      expect(result.problem, isNull);
      final JsonObject reply = decodeObject(result.reply);
      final WorkspaceId workspaceId = WorkspaceId(reply['id']! as String);
      final Workspace created = rig.dependencies.workspaceRepository
          .listWorkspaces()
          .singleWhere((Workspace workspace) => workspace.id == workspaceId);
      expect(created.name, name);
    }
  });

  testWidgets('test_carry_out_property_unknown_items_are_explained', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90305);
    for (final AgonItemKind kind in AgonItemKind.values) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final String missingId = 'missing-${random.nextInt(1000)}';

      final AgonResult result = await rig.carryOut(
        tester,
        'open',
        <String, Object?>{'kind': kind.wireName, 'id': missingId},
      );

      expect(result.problem, contains(missingId), reason: kind.wireName);
      expect(rig.navigation.currentRoute, agonRigStart);
    }
  });

  testWidgets('test_carry_out_property_a_refused_write_leaves_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90307);
    for (int i = 0; i < _journeyIterations; i += 1) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final AgonResult created = await rig.carryOut(
        tester,
        'create_project',
        buildAgonItemArguments(
          kind: AgonItemKind.project,
          title: 'site-${random.nextInt(1000)}',
          dependencies: rig.dependencies,
        ),
      );
      final JsonObject addition = _changeArguments(
        rig,
        created.item!,
        'api-${random.nextInt(1000)}',
      );
      await rig.carryOut(tester, 'create_repository', addition);

      final AgonResult refused = await rig.carryOut(
        tester,
        'create_repository',
        addition,
      );

      expect(refused.problem, isNotNull);
      expect(refused.item, isNull);
      expect(rig.navigation.currentRoute, isNot(isA<AgonWorkRoute>()));
      expect(rig.dependencies.agonStage.work, isNull);
    }
  });
}
