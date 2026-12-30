import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/changed_files_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/chat_beside_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_side_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_terminal_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_panel.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/gallery/gallery_runners.dart';
import '../../../support/random_inputs.dart';
import 'support/task_run_screen_scenes.dart';

const String _taskPath = 'app/lib/main.dart';

typedef _PumpedPanel = ({Run run, RunStep shownStep, List<String> calls});

Future<_PumpedPanel> _pumpPanel(
  WidgetTester tester,
  Random random, {
  required RunPanelContent content,
  required PanelSide side,
}) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final Run run = randomRunPageScene(random).run;
  final RunStep shownStep = pickOne(random, run.steps);
  final List<String> calls = <String>[];
  await pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: RunSidePanel(
      content: content,
      side: side,
      run: run,
      shownStep: shownStep,
      project: null,
      dependencies: dependencies,
      onFileOpened: calls.add,
      onMoved: () => calls.add('moved'),
      onClosed: () => calls.add('closed'),
    ),
  );
  await pumpFrames(tester);
  return (run: run, shownStep: shownStep, calls: calls);
}

Future<void> _expectClosedBy(
  WidgetTester tester,
  _PumpedPanel panel,
  String label,
) async {
  panel.calls.clear();
  await tester.tap(find.byTooltip(label));
  expect(panel.calls, <String>['closed']);
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_run_side_panel_property_a_terminal_shows_its_place', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88461);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TerminalPlace place = TerminalPlace.homeOf(
        pickOne(random, galleryRunners).deviceId,
      );
      final PanelSide side = pickOne(random, PanelSide.values);
      final _PumpedPanel panel = await _pumpPanel(
        tester,
        random,
        content: TerminalContent(place),
        side: side,
      );

      final RunTerminalPanel terminal = tester.widget<RunTerminalPanel>(
        find.byType(RunTerminalPanel),
      );
      expect(terminal.place, place);
      expect(terminal.side, side);
      terminal.onMoved();
      expect(panel.calls, <String>['moved']);
      await _expectClosedBy(tester, panel, closeTerminalLabel);
    }
  });

  testWidgets('test_run_side_panel_property_changes_show_those_of_the_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88462);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PumpedPanel panel = await _pumpPanel(
        tester,
        random,
        content: const ChangedFilesContent(),
        side: pickOne(random, PanelSide.values),
      );

      final ChangedFilesPanel changes = tester.widget<ChangedFilesPanel>(
        find.byType(ChangedFilesPanel),
      );
      expect(changes.run, same(panel.run));
      changes.onFileOpened(_taskPath);
      expect(panel.calls, <String>[_taskPath]);
      await _expectClosedBy(tester, panel, closeChangesLabel);
    }
  });

  testWidgets('test_run_side_panel_property_a_file_is_read_from_the_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88463);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _PumpedPanel panel = await _pumpPanel(
        tester,
        random,
        content: FileContent(
          taskPath: _taskPath,
          openedAt: randomUtcMoment(random),
        ),
        side: pickOne(random, PanelSide.values),
      );

      final TaskFilePanel file = tester.widget<TaskFilePanel>(
        find.byType(TaskFilePanel),
      );
      expect(file.taskPath, _taskPath);
      expect(file.shownPath, shortenTaskPath(run: panel.run, path: _taskPath));
      expect(file.branch, panel.run.worktreeBranch);
      expect(file.runnerId, panel.shownStep.runner);
      await _expectClosedBy(tester, panel, closeFileLabel);
    }
  });
}
