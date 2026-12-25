import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/runner_terminal.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/screens/task_run/chat_beside_panel.dart';
import 'package:agent_orchestration/screens/task_run/run_terminal_panel.dart';
import 'package:agent_orchestration/screens/terminals/terminal_offer.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/fresh_app_pumps.dart';
import '../../support/random_inputs.dart';

const Key _chatKey = ValueKey<String>('test-chat');
const Key _panelKey = ValueKey<String>('test-panel');
const double _widthTolerance = 0.01;
const double _leastPartHeight = 256;

void main() {
  test('test_opposite_property_two_moves_change_nothing', () {
    for (final PanelSide side in PanelSide.values) {
      expect(side.opposite, isNot(side));
      expect(side.opposite.opposite, side);
    }
  });

  testWidgets('test_chat_beside_panel_property_shares_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PanelSide side = pickOne(random, PanelSide.values);
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: ChatBesidePanel(
          chat: const SizedBox.expand(key: _chatKey),
          sidePanel: SidePanel(
            side: side,
            content: const SizedBox.expand(key: _panelKey),
          ),
        ),
      );
      final Rect chat = tester.getRect(find.byKey(_chatKey));
      final Rect panel = tester.getRect(find.byKey(_panelKey));
      final double windowWidth = tester.view.physicalSize.width;

      expect(chat.width, closeTo(panel.width, _widthTolerance));
      expect(chat.height, closeTo(panel.height, _widthTolerance));
      if (LayoutSize.forWidth(windowWidth).isLarge) {
        expect(panel.left < chat.left, side == PanelSide.left);
        expect(panel.top, chat.top);
      } else {
        expect(panel.top, greaterThan(chat.bottom));
        expect(panel.height, greaterThanOrEqualTo(_leastPartHeight));
      }
    }
  });

  testWidgets('test_chat_beside_panel_property_the_chat_alone_fills_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpInFreshAppAtRandomWidth(
        tester,
        random: random,
        child: const ChatBesidePanel(
          chat: SizedBox.expand(key: _chatKey),
          sidePanel: null,
        ),
      );

      expect(
        tester.getSize(find.byKey(_chatKey)),
        tester.getSize(find.byType(ChatBesidePanel)),
      );
    }
  });

  test('test_find_step_terminal_place_property_needs_the_steps_runner', () {
    final AppDependencies dependencies = buildGalleryDependencies();
    final AppServerState serverState = dependencies.workspaceRepository
        .findAppServerStatus()
        .state;

    for (final Task task in dependencies.taskRepository.listTasks()) {
      for (final Run run in dependencies.taskRepository.listRuns(task.id)) {
        for (final RunStep step in run.steps) {
          final TerminalPlace? place = findStepTerminalPlace(
            run: run,
            step: step,
            dependencies: dependencies,
          );
          final bool isReached = dependencies.runnerRepository
              .listRunners()
              .where((Runner runner) => runner.deviceId == step.runner)
              .any(
                (Runner runner) => offersTerminal(
                  runner: runner,
                  thisDevice: dependencies.deviceRepository.currentDevice(),
                  serverState: serverState,
                ),
              );

          expect(place != null, isReached);
          if (place != null) {
            expect(place.runnerId, step.runner);
            expect(place.runId, run.id);
          }
        }
      }
    }
  });
}
