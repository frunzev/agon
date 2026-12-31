import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_switcher_dialog.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_other_workspace_steps.dart';
import 'main_agent_talk_steps.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';

const String _showRequestOpening = 'show ';
const String _switchRequestOpening = 'switch to ';
const String _renameRequestOpening = 'rename ';
const String _renameRequestMiddle = ' to ';

List<MainAgentUiStep> listMainAgentWorkspaceSteps() {
  return <MainAgentUiStep>[
    const MainAgentUiStep(
      pattern: 'the workspaces {string} and {string} exist',
      handler: _createWorkspaces,
    ),
    const MainAgentUiStep(
      pattern: '{string} is open',
      handler: _openWorkspace,
    ),
    const MainAgentUiStep(
      pattern: 'the user tells Agon {string}',
      handler: _tellAgon,
    ),
    const MainAgentUiStep(
      pattern: 'the app opens the project {string}',
      handler: checkOpenTask,
    ),
    const MainAgentUiStep(
      pattern: 'the app shows the workspace {string}',
      handler: _checkShownWorkspace,
    ),
    const MainAgentUiStep(
      pattern: 'the list has only the buttons {string} and {string}',
      handler: _checkButtonsOfList,
    ),
    const MainAgentUiStep(
      pattern: 'the user closes the list of workspaces',
      handler: _closeList,
    ),
    const MainAgentUiStep(
      pattern: 'the user wrote {string} to Agon in {string}',
      handler: _writeInWorkspace,
    ),
    const MainAgentUiStep(
      pattern: 'the user switches to the workspace {string}',
      handler: _switchWorkspace,
    ),
    const MainAgentUiStep(
      pattern: 'the chat with Agon still shows {string}',
      handler: checkChatShows,
    ),
    ...listMainAgentOtherWorkspaceSteps(),
  ];
}

Future<Workspace> _findOrCreateWorkspace(
  MainAgentUiWorld world,
  String name,
) async {
  final WorkspaceRepository workspaces =
      world.dependencies.workspaceRepository;
  for (final Workspace workspace in workspaces.listWorkspaces()) {
    if (workspace.name == name) {
      return workspace;
    }
  }
  return await workspaces.createWorkspace(name: name);
}

Future<void> _openWorkspaceNamed(MainAgentUiWorld world, String name) async {
  final Workspace workspace = await _findOrCreateWorkspace(world, name);
  await world.dependencies.workspaceRepository.switchWorkspace(workspace.id);
}

Future<void> _createWorkspaces(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String name in captures.texts) {
    await _findOrCreateWorkspace(world, name);
  }
}

Future<void> _openWorkspace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _openWorkspaceNamed(world, captures.texts.single);
}

Future<void> _tellAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String request = captures.texts.single;
  if (request.startsWith(_showRequestOpening)) {
    await _tellAgonToShow(world, request);
  } else if (request.startsWith(_switchRequestOpening)) {
    await _tellAgonToSwitch(world, request);
  } else if (request.startsWith(_renameRequestOpening)) {
    await _tellAgonToRename(world, request);
  } else {
    await tellAgonToOpen(world, captures, table);
  }
}

Future<void> _tellAgonToShow(MainAgentUiWorld world, String request) async {
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'open_section',
      'section': request.substring(_showRequestOpening.length),
    },
  ]);
  await world.writeToAgon(request);
  await world.letAgonFinish();
}

Future<void> _tellAgonToSwitch(MainAgentUiWorld world, String request) async {
  final Workspace workspace = await _findOrCreateWorkspace(
    world,
    request.substring(_switchRequestOpening.length),
  );
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'open_workspace',
      'workspace_id': workspace.id.value,
    },
  ]);
  await world.writeToAgon(request);
  await world.letAgonFinish();
}

Future<void> _tellAgonToRename(MainAgentUiWorld world, String request) async {
  final [String name, String newName] = request
      .substring(_renameRequestOpening.length)
      .split(_renameRequestMiddle);
  final Workspace open = world.dependencies.workspaceRepository
      .currentWorkspace();
  if (open.name == name) {
    world.answerWithActions(<JsonObject>[
      <String, Object?>{
        'command': 'rename_workspace',
        'workspace_id': open.id.value,
        'name': newName,
      },
    ]);
  } else {
    final AgonItem project = world.findItem(name);
    world.answerWithActions(<JsonObject>[
      <String, Object?>{
        'command': 'update_project',
        'project_id': project.id,
        'name': newName,
        'approval_policy': null,
      },
    ]);
    world.rememberItem(
      newName,
      AgonItem(kind: project.kind, id: project.id, title: newName),
    );
  }

  await world.writeToAgon(request);
  await world.letAgonFinish();
}

Future<void> _checkButtonsOfList(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder buttons = find.descendant(
    of: find.byType(WorkspaceSwitcherDialog),
    matching: find.byType(AppButton),
  );
  expect(
    world.tester.widgetList<AppButton>(buttons).map((button) => button.label),
    unorderedEquals(captures.texts),
  );
}

Future<void> _closeList(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pressOn(world.tester, findPressable('Close'));
  expect(find.byType(WorkspaceSwitcherDialog), findsNothing);
}

Future<void> _checkShownWorkspace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder shownName = find.descendant(
    of: find.byType(SideRail),
    matching: find.text(captures.texts.single),
  );
  expect(shownName, findsOneWidget);
}

Future<void> _writeInWorkspace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String message, String workspaceName] = captures.texts;
  await _openWorkspaceNamed(world, workspaceName);
  await world.writeToAgon(message);
  await pumpFrames(world.tester);
}

Future<void> _switchWorkspace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String name = captures.texts.single;
  await _findOrCreateWorkspace(world, name);
  await openWorkspaces(world);
  final Finder row = find.descendant(
    of: find.byType(WorkspaceSwitcherDialog),
    matching: find.text(name),
  );
  await world.tester.tap(row);
  await pumpFrames(world.tester);
  expect(world.dependencies.workspaceRepository.currentWorkspace().name, name);
}
