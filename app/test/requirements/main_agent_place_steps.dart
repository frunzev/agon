import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/screens/agon/agon_chat_view.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/agon/agon_message_box.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_page_steps.dart';
import 'main_agent_ui_world.dart';

const AppRoute _openPage = SectionRoute(AppSection.approvals);
const double _mostSpaceUnderBox = 40;

Finder _findInAgon(Finder wanted) {
  return find.descendant(of: find.byType(AgonFrame), matching: wanted);
}

Future<void> closeAgonChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAppIfClosed();
  world.navigation.closeAgon();
  await pumpFrames(world.tester);
  expect(find.byType(AgonFrame), findsNothing);
}

Future<void> checkBoxAtBottom(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect box = world.tester.getRect(find.byType(AgonMessageBox));
  final Rect page = world.tester.getRect(find.byType(AppPage));

  expect(find.byType(AgonFrame), findsNothing);
  expect(page.bottom, lessThanOrEqualTo(box.top));
  expect(desktopSize.height - box.bottom, lessThan(_mostSpaceUnderBox));
}

Future<void> checkShownPlace(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(AgonMessageBox),
      matching: find.text('Agon sees ${captures.texts.single}'),
    ),
    findsOneWidget,
  );
}

MainAgentStepHandler choosePlacement(AgonPlacement placement) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await world.dependencies.agonPlacementStore.savePlacement(placement);
  };
}

Future<void> writeFromASection(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(_openPage);
  await world.writeToAgon('what is running?');
  await pumpFrames(world.tester);
}

Future<void> checkChatAboveBox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect page = world.tester.getRect(find.byType(AppPage));
  final Rect chat = world.tester.getRect(find.byType(AgonChatView));
  final Rect box = world.tester.getRect(find.byType(AgonMessageBox));

  expect(chat.bottom, lessThanOrEqualTo(box.top));
  expect(page.bottom, lessThanOrEqualTo(chat.top));
  expect(desktopSize.height - box.bottom, lessThan(_mostSpaceUnderBox));
}

Future<void> checkPopup(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect page = world.tester.getRect(find.byType(AppPage));
  final Rect popup = world.tester.getRect(find.byType(AgonFrame));

  expect(page.contains(popup.topLeft), isTrue);
  expect(page.contains(popup.bottomRight), isTrue);
}

Future<void> checkPanel(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect page = world.tester.getRect(find.byType(AppPage));
  final Rect panel = world.tester.getRect(find.byType(AgonFrame));

  expect(panel.left, greaterThanOrEqualTo(page.right));
  expect(panel.right, lessThanOrEqualTo(desktopSize.width));
}

Future<void> checkSectionStaysOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.currentRoute, _openPage);
}

Future<void> reopenApp(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(_openPage);
}

Future<void> startNewChat(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAgon();
  await world.tester.tap(_findInAgon(find.byTooltip('New chat')));
  await pumpFrames(world.tester);
}

Future<void> checkChatIsEmpty(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findInAgon(find.byType(UserMessageView)), findsNothing);
  expect(_findInAgon(find.byType(AgentMessageView)), findsNothing);
}

Future<void> checkBoxIsReady(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  const String nextMessage = 'and now the docs';
  expect(readComposerInput(world.tester).controller.text, isEmpty);

  await world.writeToAgon(nextMessage);
  await pumpFrames(world.tester);
  expect(_findInAgon(find.text(nextMessage)), findsOneWidget);
}

Future<void> closeAndReopenAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(_findInAgon(find.byTooltip('Close')));
  await pumpFrames(world.tester);
  expect(find.byType(AgonFrame), findsNothing);
  await world.openAgon();
}
