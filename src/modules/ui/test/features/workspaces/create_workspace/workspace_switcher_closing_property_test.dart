import 'dart:math';

import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_switcher_dialog.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/random_page_windows.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../projects/add_project/workspace_switcher_inputs.dart';

typedef _Closing = Future<void> Function(WidgetTester tester);

final List<AppSection> _sections = <AppSection>[
  for (final AppSection section in AppSection.values)
    if (section != AppSection.more) section,
];
const List<_Closing> _closings = <_Closing>[
  _pressClose,
  _pressOutside,
  _pressCurrentWorkspace,
];

Future<void> _pressClose(WidgetTester tester) {
  return tapButtonLabelled(tester, 'Close');
}

Future<void> _pressOutside(WidgetTester tester) async {
  tester.widget<ModalBarrier>(findSwitcherScrim()).onDismiss!();
}

Future<void> _pressCurrentWorkspace(WidgetTester tester) async {
  await tester.tap(
    find.descendant(
      of: find.byType(WorkspaceSwitcherDialog),
      matching: find.text('Current'),
    ),
  );
}

void main() {
  testWidgets('test_close_switcher_property_the_page_below_shows_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1062601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: randomPageWindowSize(random),
        route: SectionRoute(pickOne(random, _sections)),
        dependencies: buildSwitcherDependencies(random),
      );
      final List<AppRoute> routesBefore = navigation.routes;
      navigation.openRoute(const WorkspaceSwitcherRoute());
      await pumpFrames(tester);

      await pickOne(random, _closings)(tester);
      await pumpFrames(tester);

      expect(navigation.routes, routesBefore);
      expect(find.byType(WorkspaceSwitcherDialog), findsNothing);
    }
  });
}
