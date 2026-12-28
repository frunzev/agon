import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/screens/projects.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../support/planned_refusal.dart';
import '../support/refusing_place_repositories.dart';
import '../workflows/support/moving_on_while_held.dart';
import 'workspace_switcher_inputs.dart';

Future<void> _pressAnyOtherWorkspace(
  WidgetTester tester,
  Random random,
) async {
  final Finder otherWorkspaces = find.descendant(
    of: find.byType(WorkspaceSwitcherDialog),
    matching: find.byType(RowAction),
  );
  final int count = otherWorkspaces.evaluate().length;
  final Finder chosen = otherWorkspaces.at(random.nextInt(count));
  await tester.ensureVisible(chosen);
  await tester.pump();
  await tester.tap(chosen);
}

void main() {
  testWidgets('test_open_workspace_property_a_late_answer_opens_no_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210066);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildSwitcherDependencies(random);
      final Completer<void> hold = Completer<void>();
      final SwitcherPage page = await openSwitcher(
        tester,
        random,
        dependencies: replaceRepositories(
          dependencies,
          workspaceRepository: RefusingWorkspaceRepository(
            stored: dependencies.workspaceRepository,
            refusal: PlannedRefusal()..heldAnswer = hold,
          ),
        ),
      );

      await _pressAnyOtherWorkspace(tester, random);
      await checkMovingOnOutlastsHeldSave(
        tester,
        random: random,
        navigation: page.navigation,
        hold: hold,
      );
    }
  });
}
