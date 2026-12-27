import 'dart:math';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_stage.dart';
import 'package:agent_orchestration/agon/agon_typing.dart';
import 'package:agent_orchestration/agon/agon_work.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/agon/agon_work_screen.dart';
import 'package:agent_orchestration/screens/agon/agon_writing_bar.dart';
import 'package:agent_orchestration/screens/task_run/task_run_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/random_inputs.dart';
import '../../support/scripted_agon.dart';

typedef OpenedAgon = ({AppNavigation navigation, AgonStage stage});

const double _narrowestWindow = 390;
const double _widestWindow = 1600;
const double _lowestWindow = 700;
const double _highestWindow = 1100;
const int _chatWords = 4000;
const int _mostDetailWords = 400;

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
}
