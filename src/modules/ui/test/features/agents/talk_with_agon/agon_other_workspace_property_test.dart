import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_item_arguments.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';
import 'support/agon_command_runs.dart';
import 'support/agon_scoped_items.dart';
import 'support/agon_worker_rig.dart';

const int _iterationsPerKind = 3;
const List<String> _moreWorkspaces = <String>['team', 'shop'];

Future<List<WorkspaceId>> _pickOtherWorkspaces(
  Random random,
  WorkspaceRepository workspaces,
) async {
  for (final String name in _moreWorkspaces) {
    await workspaces.createWorkspace(name: name);
  }
  final WorkspaceId openId = workspaces.currentWorkspace().id;
  final List<WorkspaceId> others = <WorkspaceId>[
    for (final Workspace workspace in workspaces.listWorkspaces())
      if (workspace.id != openId) workspace.id,
  ];
  return <WorkspaceId>{
    pickOne(random, others),
    ...pickSome(random, others),
  }.toList();
}

typedef _WorkBesideOthers = ({
  AgonWorkerRig rig,
  WorkspaceId openId,
  List<WorkspaceId> others,
});

Future<_WorkBesideOthers> _startWorkBesideOthers(Random random) async {
  final AgonWorkerRig rig = AgonWorkerRig();
  final WorkspaceRepository workspaces = rig.dependencies.workspaceRepository;
  return (
    rig: rig,
    openId: workspaces.currentWorkspace().id,
    others: await _pickOtherWorkspaces(random, workspaces),
  );
}

Future<void> _expectDoneInOthers(
  _WorkBesideOthers work, {
  required AgonResult saved,
}) async {
  final AgonWorkerRig rig = work.rig;
  final WorkspaceRepository workspaces = rig.dependencies.workspaceRepository;
  expect(workspaces.currentWorkspace().id, work.openId);
  expect(saved.problem, isNull);
  final AgonItem item = saved.item!;
  expect(rig.navigation.currentRoute, SectionRoute(item.kind.section));

  for (final WorkspaceId place in work.others) {
    await workspaces.switchWorkspace(place);
    final AgonItem found = findAgonItem(
      kind: item.kind,
      id: item.id,
      dependencies: rig.dependencies,
    );
    expect(found.title, item.title);
  }
}

void main() {
  testWidgets('test_write_item_property_made_for_other_workspaces_is_done', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90314);
    for (final AgonItemKind kind in scopedItemKinds) {
      for (int i = 0; i < _iterationsPerKind; i += 1) {
        final _WorkBesideOthers work = await _startWorkBesideOthers(random);

        final AgonResult made = await work.rig.carryOut(
          tester,
          'create_${kind.wireName}',
          buildScopedItemFields(
            kind: kind,
            title: 'item-${random.nextInt(1000)}',
            workspaceIds: work.others,
            dependencies: work.rig.dependencies,
          ),
        );

        await _expectDoneInOthers(work, saved: made);
      }
    }
  });

  testWidgets('test_write_item_property_moved_to_other_workspaces_is_done', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90315);
    for (final AgonItemKind kind in scopedItemKinds) {
      for (int i = 0; i < _iterationsPerKind; i += 1) {
        final _WorkBesideOthers work = await _startWorkBesideOthers(random);
        final AgonItem item = await saveAgonItem(
          kind: kind,
          title: 'item-${random.nextInt(1000)}',
          dependencies: work.rig.dependencies,
        );

        final AgonResult moved = await work.rig.carryOut(
          tester,
          nameChangeCommand(kind),
          buildItemChange(
            item,
            buildScopedItemFields(
              kind: kind,
              title: item.title,
              workspaceIds: work.others,
              dependencies: work.rig.dependencies,
            ),
          ),
        );

        await _expectDoneInOthers(work, saved: moved);
        expect(moved.item!.id, item.id);
      }
    }
  });

  test('test_is_agon_item_missing_property_follows_the_workspaces', () async {
    final Random random = seededRandom(90316);
    for (final AgonItemKind kind in scopedItemKinds) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final WorkspaceRepository workspaces = dependencies.workspaceRepository;
      final List<WorkspaceId> others = await _pickOtherWorkspaces(
        random,
        workspaces,
      );
      final String savedId = await writeAsAgon(
        'create_${kind.wireName}',
        dependencies,
        buildScopedItemFields(
          kind: kind,
          title: 'item',
          workspaceIds: others,
          dependencies: dependencies,
        ),
      );
      final AgonItem item = AgonItem(kind: kind, id: savedId, title: 'item');

      for (final Workspace workspace in workspaces.listWorkspaces()) {
        await workspaces.switchWorkspace(workspace.id);
        expect(
          isAgonItemMissing(item, dependencies),
          !others.contains(workspace.id),
          reason: '${kind.wireName} in ${workspace.name}',
        );
      }
    }
  });
}
