import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_link.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/message_box_menus.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const List<MainAgentUiStep> mainAgentSwitchSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the user picks {string} as the place of the chat',
    handler: _pickPlace,
  ),
  MainAgentUiStep(
    pattern: 'the user opens the projects on a phone',
    handler: _openProjectsOnPhone,
  ),
  MainAgentUiStep(
    pattern: 'the workspace above the projects is {string}',
    handler: _checkWorkspaceAboveProjects,
  ),
];

Future<void> _pickPlace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pickPlace(world.tester, captures.texts.single);

Future<void> _openProjectsOnPhone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.windowSize = phoneSize;
  await world.openApp(const SectionRoute(AppSection.projects));
}

Future<void> _checkWorkspaceAboveProjects(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WorkspaceLinkButton shown = world.tester.widget(
    find.byType(WorkspaceLinkButton),
  );
  expect(shown.workspaceName, captures.texts.single);
}

Future<void> pickPlace(WidgetTester tester, String place) {
  return chooseInBox(
    tester,
    box: find.byType(AgonPlaceSelect),
    menuLabel: agonPlaceMenuLabel,
    optionLabel: place,
  );
}
