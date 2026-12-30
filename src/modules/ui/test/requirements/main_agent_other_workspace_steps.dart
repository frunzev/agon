import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/agents/talk_with_agon/support/agon_command_runs.dart';
import '../features/agents/talk_with_agon/support/agon_scoped_items.dart';
import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_page_steps.dart';
import 'main_agent_talk_steps.dart';
import 'main_agent_ui_world.dart';

const String _itemTitle = 'Ship the site';

List<MainAgentUiStep> listMainAgentOtherWorkspaceSteps() {
  return <MainAgentUiStep>[
    for (final AgonItemKind kind in scopedItemKinds) ...<MainAgentUiStep>[
      MainAgentUiStep(
        pattern: 'Agon made a ${kind.wireName} only for {string}',
        handler: _makeOnlyFor(kind),
      ),
      MainAgentUiStep(
        pattern: 'Agon makes a ${kind.wireName} only for {string}',
        handler: _makeOnlyFor(kind),
      ),
      MainAgentUiStep(
        pattern: 'Agon moves the ${kind.wireName} to {string}',
        handler: _moveTo(kind),
      ),
      MainAgentUiStep(
        pattern: 'Agon reads that the ${kind.wireName} is saved',
        handler: _checkSaved(kind),
      ),
      MainAgentUiStep(
        pattern: 'the chat shows the ${kind.wireName} as {string}',
        handler: _checkShownState,
      ),
      MainAgentUiStep(
        pattern:
            'the chat links to the ${kind.wireName} '
            'when the user opens {string}',
        handler: _checkLinkIn,
      ),
    ],
  ];
}

WorkspaceId _findWorkspaceId(MainAgentUiWorld world, String name) {
  return world.dependencies.workspaceRepository
      .listWorkspaces()
      .singleWhere((Workspace workspace) => workspace.name == name)
      .id;
}

JsonObject _buildFields(
  MainAgentUiWorld world,
  AgonItemKind kind,
  String workspaceName,
) {
  return buildScopedItemFields(
    kind: kind,
    title: _itemTitle,
    workspaceIds: <WorkspaceId>[_findWorkspaceId(world, workspaceName)],
    dependencies: world.dependencies,
  );
}

MainAgentStepHandler _makeOnlyFor(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await world.letAgonAct(<String, Object?>{
      'command': 'create_${kind.wireName}',
      ..._buildFields(world, kind, captures.texts.single),
    });
  };
}

MainAgentStepHandler _moveTo(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    final AgonItem item = world.readLastResult().item!;
    await world.letAgonAct(<String, Object?>{
      'command': nameChangeCommand(kind),
      ...buildItemChange(
        item,
        _buildFields(world, kind, captures.texts.single),
      ),
    });
  };
}

MainAgentStepHandler _checkSaved(AgonItemKind kind) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    final AgonResult saved = world.readLastResult();
    expect(saved.problem, isNull);
    expect(saved.item!.kind, kind);
  };
}

Future<void> _checkShownState(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem item = world.readLastResult().item!;
  final int cardCount = findInAgonChat(item.title).evaluate().length;
  expect(findInAgonChat(captures.texts.single), findsNWidgets(cardCount));
}

Future<void> _checkLinkIn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonItem item = world.readLastResult().item!;
  await world.dependencies.workspaceRepository.switchWorkspace(
    _findWorkspaceId(world, captures.texts.single),
  );
  await pumpFrames(world.tester);

  await world.tester.tap(findInAgonChat(item.title).first);
  await pumpFrames(world.tester);

  expect(
    world.navigation.currentRoute,
    findAgonItemPage(item: item, dependencies: world.dependencies),
  );
}
