import 'dart:async';

import 'package:agent_orchestration/features/main_window/menu/rail_workspace_header.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_link.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/screens/back_link_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';

final class PagesUiWorld implements PageUiWorld {
  PagesUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester);

  @override
  final MainAgentUiWorld app;
  final Completer<void> lateAnswer = Completer<void>();
  List<String> textsBeforeOpening = const <String>[];

  void rememberTexts() {
    textsBeforeOpening = listShownTexts(app.tester);
  }
}

final List<StepDefinition<PagesUiWorld>> pagesSteps =
    <StepDefinition<PagesUiWorld>>[
      ...listPageSteps<PagesUiWorld>(),
      const StepDefinition<PagesUiWorld>(
        pattern: 'the user presses the entry {string}',
        handler: _pressEntry,
      ),
      const StepDefinition<PagesUiWorld>(
        pattern: 'the user opens the list of workspaces',
        handler: _openWorkspaces,
      ),
      const StepDefinition<PagesUiWorld>(
        pattern: 'the user goes back',
        handler: _goBack,
      ),
      const StepDefinition<PagesUiWorld>(
        pattern: 'the page {string} opens',
        handler: _checkOpenPage,
      ),
      const StepDefinition<PagesUiWorld>(
        pattern: 'the user presses {string} and then {string}',
        handler: _openAndClose,
      ),
      const StepDefinition<PagesUiWorld>(
        pattern: 'the page looks the same as before',
        handler: _checkSameTexts,
      ),
    ];

List<String> listShownTexts(WidgetTester tester) {
  return <String>[
    for (final RichText shown in tester.widgetList<RichText>(
      find.byType(RichText),
    ))
      shown.text.toPlainText(),
  ];
}

Finder findPage(String title) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is PageHeader && widget.title == title,
  );
}

Future<void> pressEntry(WidgetTester tester, String entry) {
  final Finder entries = find.descendant(
    of: find.byType(AppPage),
    matching: find.text(entry),
  );
  return pressOn(tester, entries.first);
}

Future<void> openWorkspaces(MainAgentUiWorld world) {
  final String workspaceName = world.dependencies.workspaceRepository
      .currentWorkspace()
      .name;
  return pressOn(world.tester, findWorkspaceName(workspaceName).first);
}

Finder findWorkspaceName(String workspaceName) {
  final Finder namedPlaces = find.byWidgetPredicate(
    (Widget widget) =>
        widget is RailWorkspaceHeader || widget is WorkspaceLinkButton,
  );
  return find.descendant(
    of: namedPlaces,
    matching: find.textContaining(workspaceName),
  );
}

Future<void> openAndClose(
  PagesUiWorld world, {
  required String opening,
  required String closing,
}) async {
  world.rememberTexts();
  await pressOn(world.app.tester, findPressable(opening).first);
  expect(listShownTexts(world.app.tester), isNot(world.textsBeforeOpening));
  await pressOn(world.app.tester, findPressable(closing));
}

Future<void> _pressEntry(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressEntry(world.app.tester, captures.texts.single);

Future<void> _openWorkspaces(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  world.rememberTexts();
  return openWorkspaces(world.app);
}

Future<void> _goBack(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => tapBackLink(world.app.tester);

Future<void> _checkOpenPage(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPage(captures.texts.single), findsOneWidget);
}

Future<void> _openAndClose(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openAndClose(
  world,
  opening: captures.texts.first,
  closing: captures.texts.last,
);

Future<void> _checkSameTexts(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listShownTexts(world.app.tester), world.textsBeforeOpening);
}
