import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_screen.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_bar.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_typing.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_sight_checks.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';
import '../../../support/scripted_agon.dart';
import '../../workflows/design_workflow/support/step_box_finder.dart';

typedef OpenedAgon = ({AppNavigation navigation, AgonStage stage});

const double _narrowestWindow = 390;
const double _widestWindow = 1600;
const double _lowestWindow = 700;
const double _highestWindow = 1100;
const int _chatWords = 4000;
const int _mostDetailWords = 400;
const int _mostSteps = 12;
const int _mostLanes = 3;
const double _laneWidth = 240;
const double _rowHeight = 152;
const int _longestPause = 300;
const Duration _addingAStep = Duration(milliseconds: 500);

Future<OpenedAgon> _openAgonWithLongChat(
  WidgetTester tester,
  Random random,
) async {
  final AppDependencies dependencies = ScriptedAgon().joinTo(
    buildGalleryDependencies(),
  );
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: Size(
      randomWidth(random, least: _narrowestWindow, most: _widestWindow),
      randomWidth(random, least: _lowestWindow, most: _highestWindow),
    ),
    route: const SectionRoute(AppSection.tasks),
    dependencies: dependencies,
  );
  await dependencies.agonRepository.sendMessage('word ' * _chatWords);
  navigation.openAgon();
  await pumpFrames(tester);
  return (navigation: navigation, stage: dependencies.agonStage);
}

AgonWork _buildTaskWork(Random random) {
  return AgonWork(
    kind: AgonItemKind.task,
    heading: 'New task',
    fields: <ItemField>[
      ItemField(label: 'Title', text: 'Fix ${randomText(random)}'),
      ItemField(
        label: 'Details',
        text: 'word ' * random.nextInt(_mostDetailWords),
      ),
    ],
    steps: const <WorkflowAgent>[],
    connections: const <AgentConnection>[],
  );
}

AgonWork _buildWorkflowWork(Random random) {
  final int laneCount = 1 + random.nextInt(_mostLanes);
  final int stepCount = 1 + random.nextInt(_mostSteps);
  final List<int> rows = List<int>.generate(stepCount, (int row) => row);
  rows.shuffle(random);

  return AgonWork(
    kind: AgonItemKind.workflow,
    heading: 'New workflow',
    fields: const <ItemField>[],
    steps: <WorkflowAgent>[
      for (int index = 0; index < stepCount; index += 1)
        randomAgent(random, index).copyWith(
          position: CanvasPosition(
            horizontal: random.nextInt(laneCount) * _laneWidth,
            vertical: rows[index] * _rowHeight,
          ),
        ),
    ],
    connections: const <AgentConnection>[],
  );
}

void main() {
  testWidgets('test_build_property_agon_covers_no_page_it_writes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90541);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedAgon opened = await _openAgonWithLongChat(tester, random);
      opened.stage.open(_buildTaskWork(random));
      opened.navigation.openRoute(const AgonWorkRoute(AppSection.tasks));
      await pumpFrames(tester);

      final Rect page = tester.getRect(find.byType(AgonWorkScreen));
      final Rect chat = tester.getRect(find.byType(AgonFrame));

      expect(page.bottom, lessThanOrEqualTo(chat.top));
      expect(page.height, greaterThan(0));
    }
  });

  testWidgets('test_build_property_agon_covers_no_message_it_writes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90542);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedAgon opened = await _openAgonWithLongChat(tester, random);
      opened.navigation.openRoute(const TaskRunRoute(GalleryRunIds.release42));
      await pumpFrames(tester);
      final String message = 'Use ${randomText(random)}';
      final Future<void> typing = opened.stage.typeTaskMessage(message);
      await tester.pump();

      final Rect writing = tester.getRect(find.byType(AgonWritingBar));
      final Rect task = tester.getRect(find.byType(TaskRunScreen));
      final Rect chat = tester.getRect(find.byType(AgonFrame));

      expect(task.bottom, lessThanOrEqualTo(writing.top));
      expect(writing.bottom, lessThanOrEqualTo(chat.top));
      expect(writing.height, greaterThan(0));

      await tester.pump(measureTyping(message));
      await typing;
      opened.stage.finishTaskMessage();
      await pumpFrames(tester);
    }
  });

  testWidgets('test_build_property_the_step_being_added_is_in_sight', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90543);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedAgon opened = await _openAgonWithLongChat(tester, random);
      opened.navigation.openRoute(const AgonWorkRoute(AppSection.workflows));
      await pumpFrames(tester);
      final AgonWork work = _buildWorkflowWork(random);
      final Future<void> building = opened.stage.play(work);
      await tester.pump();

      for (final WorkflowAgent step in work.steps) {
        await tester.pump();
        expectInSightOfPage(tester, findStepBox(step.id));
        await tester.pump(_addingAStep);
      }
      await building;
    }
  });

  testWidgets('test_build_property_the_newest_words_are_in_sight', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90544);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedAgon opened = await _openAgonWithLongChat(tester, random);
      opened.navigation.openRoute(const AgonWorkRoute(AppSection.tasks));
      await pumpFrames(tester);
      final Future<void> writing = opened.stage.play(_buildTaskWork(random));

      while (opened.stage.activity != null) {
        await tester.pump();
        expectNewestWordsInSight(tester);
        await tester.pump(
          Duration(milliseconds: 1 + random.nextInt(_longestPause)),
        );
      }
      await writing;
    }
  });
}
