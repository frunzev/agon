import 'package:agent_orchestration/features/main_window/menu/app_shell.dart';
import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/features/main_window/windows/window_menu.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/data/node_backed/support/run_in_one_workspace.dart';
import '../shared/data/node_backed/support/run_writer.dart';
import '../support/app_harness.dart';
import '../support/hosted_windows.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';

final class WindowsUiWorld {
  WindowsUiWorld({required this.tester});

  final WidgetTester tester;
  late HostedWindows hosted;
  late RunInOneWorkspace started;
  late RunWriter writer;
}

typedef WindowsUiStep = StepDefinition<WindowsUiWorld>;

const List<WindowsUiStep> windowsSteps = <WindowsUiStep>[
  WindowsUiStep(
    pattern: 'the app is open in one window',
    handler: _openFirstWindow,
  ),
  WindowsUiStep(
    pattern: 'the user chooses New Window in the menu',
    handler: _chooseNewWindow,
  ),
  WindowsUiStep(
    pattern: 'the user opens the section {string} in the new window',
    handler: _openSection,
  ),
  WindowsUiStep(
    pattern: 'the user closes the new window',
    handler: _closeNewWindow,
  ),
  WindowsUiStep(
    pattern: 'the app is open in {int} windows',
    handler: _checkWindowCount,
  ),
  WindowsUiStep(
    pattern: 'only the first window stays open',
    handler: _checkOnlyFirstWindow,
  ),
  WindowsUiStep(
    pattern: 'the new window shows the section {string}',
    handler: _checkNewWindow,
  ),
  WindowsUiStep(
    pattern: 'the first window shows the section {string}',
    handler: _checkFirstWindow,
  ),
];

Future<void> _openFirstWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.hosted = await pumpHostedWindows(world.tester);
}

Future<void> _chooseNewWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => chooseNewWindow(world);

Future<void> chooseNewWindow(WindowsUiWorld world) async {
  answerWindowMenu(
    const MethodCall(openNewWindowMethod),
    windowList: world.hosted.windowList,
  );
  await pumpFrames(world.tester);
}

Future<void> _openSection(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return openSectionInWindow(
    world,
    windowIndex: listWindowNavigations(world.tester).length - 1,
    sectionLabel: captures.texts.single,
  );
}

Future<void> openSectionInWindow(
  WindowsUiWorld world, {
  required int windowIndex,
  required String sectionLabel,
}) {
  final Finder rail = find.descendant(
    of: find.byType(AppShell).at(windowIndex),
    matching: find.byType(SideRail),
  );
  return pressOn(
    world.tester,
    find.descendant(of: rail, matching: find.text(sectionLabel)),
  );
}

Future<void> _closeNewWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.hosted.nativeWindows.opened.last.closeByPerson();
  await pumpFrames(world.tester);
}

Future<void> _checkWindowCount(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int windowCount = captures.numbers.single;
  expect(world.hosted.windowList.windows, hasLength(windowCount));
  expect(find.byType(AppShell), findsNWidgets(windowCount));
}

Future<void> _checkOnlyFirstWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final OpenAppWindow openWindow = world.hosted.windowList.windows.single;
  expect(openWindow.page, isA<StartingWindowPage>());
  expect(find.byType(AppShell), findsOneWidget);
}

Future<void> _checkNewWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readWindowSections(world).last, captures.texts.single);
}

Future<void> _checkFirstWindow(
  WindowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readWindowSections(world).first, captures.texts.single);
}

List<String> readWindowSections(WindowsUiWorld world) {
  return <String>[
    for (final AppNavigation navigation in listWindowNavigations(world.tester))
      navigation.currentRoute.section.label,
  ];
}
