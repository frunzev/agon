import 'package:agent_orchestration/features/main_window/menu/bottom_tabs.dart';
import 'package:agent_orchestration/features/main_window/menu/more_screen.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_switcher_dialog.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';

final RegExp _auditWord = RegExp('audit', caseSensitive: false);

final List<MainAgentUiStep> moreSteps = <MainAgentUiStep>[
  ...listPageSteps<MainAgentUiWorld>(),
  const MainAgentUiStep(
    pattern: 'the app runs on a phone',
    handler: _usePhone,
  ),
  const MainAgentUiStep(
    pattern: 'the user opens {string} from More',
    handler: _openFromMore,
  ),
  const MainAgentUiStep(
    pattern: 'the user chooses the workspace {string} in the list',
    handler: _chooseWorkspace,
  ),
  const MainAgentUiStep(
    pattern: 'the phone shows the page {string}',
    handler: _checkPage,
  ),
  const MainAgentUiStep(
    pattern: 'More says that the workspace {string} is open',
    handler: _checkOpenWorkspace,
  ),
  const MainAgentUiStep(
    pattern: 'the page shows no audit log',
    handler: _checkNoAuditLog,
  ),
];

Future<void> _usePhone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.windowSize = phoneSize;
  await world.openApp(const SectionRoute(AppSection.tasks));
}

Future<void> _openFromMore(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openFromMore(world, captures.texts.single);

Future<void> openFromMore(MainAgentUiWorld world, String entry) async {
  await _openMore(world);
  await pressOn(
    world.tester,
    find.descendant(of: find.byType(MoreScreen), matching: find.text(entry)),
  );
}

Future<void> _openMore(MainAgentUiWorld world) async {
  await pressOn(
    world.tester,
    find.descendant(
      of: find.byType(BottomTabs),
      matching: find.text(AppSection.more.label),
    ),
  );
  await closeShownNotices(world.tester);
}

Future<void> _chooseWorkspace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => chooseListedWorkspace(world, captures.texts.single);

Future<void> chooseListedWorkspace(MainAgentUiWorld world, String name) {
  return pressOn(
    world.tester,
    find.descendant(
      of: find.byType(WorkspaceSwitcherDialog),
      matching: find.text(name),
    ),
  );
}

Future<void> _checkPage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  expect(world.navigation.currentRoute.section.label, title);
  expect(find.widgetWithText(PageHeader, title), findsOneWidget);
}

Future<void> _checkNoAuditLog(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectNoAuditLog();

void expectNoAuditLog() {
  expect(find.textContaining(_auditWord, findRichText: true), findsNothing);
}

Future<void> _checkOpenWorkspace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => checkMoreNames(world, captures.texts.single);

Future<void> checkMoreNames(
  MainAgentUiWorld world,
  String workspaceName,
) async {
  await _openMore(world);
  expect(
    find.text('Now in $workspaceName', findRichText: true),
    findsOneWidget,
  );
}
