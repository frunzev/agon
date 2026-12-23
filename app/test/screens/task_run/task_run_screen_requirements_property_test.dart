import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_board.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/random_windows.dart';
import '../../support/run_window_harness.dart';
import '../requirements/support/requirement_board_steps.dart';
import '../requirements/support/requirements_screen_rig.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);
const String _askLabel = 'Ask agent';
const String _showLabel = 'Requirements';
const String _hideLabel = 'Hide requirements';

Future<RequirementsScreenRig> _openRunWithRequirements(
  WidgetTester tester,
  Random random,
) async {
  final RequirementsScreenRig rig = RequirementsScreenRig(random);
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: randomDesktopWindowSize(random),
    route: _runRoute,
    dependencies: removeApprovals(rig.dependencies),
  );
  await tapBoardButton(tester, _showLabel);
  return rig;
}

void main() {
  testWidgets('test_task_run_screen_requirements_property_asking_writes_to_'
      'this_run', (WidgetTester tester) async {
    final Random random = seededRandom(115711);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsScreenRig rig = await _openRunWithRequirements(
        tester,
        random,
      );
      final Run run = rig.tasks.findRun(_runRoute.runId);
      final List<String> messagesBefore = rig.listMessages(run);
      final RequirementScenario scenario = await openRandomRow(tester, random);

      await tapRowButton(tester, scenario, _askLabel);

      expect(rig.listMessages(run), <String>[
        ...messagesBefore,
        buildAskAgentMessage(scenario),
      ]);
    }
  });

  testWidgets('test_task_run_screen_requirements_property_hiding_removes_the_'
      'board', (WidgetTester tester) async {
    final Random random = seededRandom(115712);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openRunWithRequirements(tester, random);
      expect(find.byType(RequirementsBoard), findsOneWidget);

      await tapBoardButton(tester, _hideLabel);

      expect(find.byType(RequirementsBoard), findsNothing);
    }
  });
}
