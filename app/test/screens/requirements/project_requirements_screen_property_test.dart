import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/requirements/project_requirements_screen.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/chat_composer_harness.dart';
import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import '../support/planned_refusal.dart';
import 'support/random_requirements.dart';
import 'support/requirement_board_steps.dart';
import 'support/requirements_screen_rig.dart';

const String _startChatLabel = 'Start a chat';
const String _newChatLabel = 'New chat';
const String _askLabel = 'Ask agent';
const String _requirementsLabel = 'Requirements';
const ProjectRoute _projectRoute = ProjectRoute(GalleryProjectIds.acmeApp);

Finder _findInChat(Finder matching) {
  return find.descendant(
    of: find.byType(RequirementsChatPanel),
    matching: matching,
  );
}

Future<void> _tapSend(WidgetTester tester) async {
  final Finder sendButton = _findInChat(findSendButton());
  await tester.ensureVisible(sendButton);
  await pumpFrames(tester);
  await tester.tap(sendButton);
  await pumpFrames(tester);
}

Future<void> _sendTyped(WidgetTester tester, String text) async {
  final Finder field = _findInChat(findComposerField());
  await tester.ensureVisible(field);
  await tester.enterText(field, text);
  await tester.pump();
  await _tapSend(tester);
}

String _readTypedText(WidgetTester tester) {
  final EditableText input = tester.widget(
    _findInChat(find.byType(EditableText)),
  );
  return input.controller.text;
}

Future<(RequirementsScreenRig, Completer<void>)> _openScreenHoldingTaskStarts(
  WidgetTester tester,
  Random random,
) async {
  final RequirementsScreenRig rig = await openRandomRequirementsScreen(
    tester,
    random,
  );
  final Completer<void> hold = Completer<void>();
  rig.taskHold.hold = hold;
  return (rig, hold);
}

void main() {
  testWidgets('test_requirements_tab_property_a_person_reviews_and_returns', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsScreenRig rig = RequirementsScreenRig(random);
      final AppNavigation navigation = await openRequirementsApp(
        tester,
        random: random,
        rig: rig,
        route: _projectRoute,
      );
      await tapBoardButton(tester, _requirementsLabel);
      expect(navigation.currentRoute, requirementsRoute);
      expect(readRows(tester).length, rig.samples.length);

      final RequirementScenario scenario = await openRandomRow(tester, random);
      await tapRowButton(tester, scenario, 'Approve');
      await tapRowButton(tester, scenario, 'High');
      final List<RequirementReview> reviews = await rig
          .dependencies
          .requirementReviewRepository
          .listReviews(GalleryProjectIds.acmeApp);
      expect(reviews.single.key.scenario, scenario.name);
      expect(reviews.single.isApproved, isTrue);
      expect(reviews.single.importance, RequirementImportance.high);

      final PageHeader header = tester.widget<PageHeader>(
        find.descendant(
          of: find.byType(ProjectRequirementsScreen),
          matching: find.byType(PageHeader),
        ),
      );
      await tapVisible(tester, find.text(header.backLink!.label).first);
      await pumpFrames(tester);
      expect(navigation.currentRoute, _projectRoute);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_send_to_agent_property_every_question_joins_one_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731502);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final (RequirementsScreenRig rig, Completer<void> hold) =
          await _openScreenHoldingTaskStarts(tester, random);
      final RequirementScenario scenario = await openRandomRow(tester, random);
      expect(find.text(_startChatLabel), findsOneWidget);

      await tapRowButton(tester, scenario, _askLabel);
      await tapRowButton(tester, scenario, _askLabel);
      hold.complete();
      await pumpFrames(tester);
      await tapRowButton(tester, scenario, 'Delete');

      expect(rig.listMessages(rig.listChats().single), <String>[
        buildAskAgentMessage(scenario),
        buildAskAgentMessage(scenario),
        buildDeleteRequestMessage(scenario),
      ]);
      expect(find.text(_newChatLabel), findsOneWidget);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_send_to_agent_property_a_refused_start_can_be_repeated', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731503);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsScreenRig rig = await openRandomRequirementsScreen(
        tester,
        random,
      );
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      final RequirementScenario scenario = await openRandomRow(tester, random);

      rig.taskRefusal.problem = refusal.problem;
      await tapRowButton(tester, scenario, _askLabel);
      expect(find.text(refusal.explanation), findsOneWidget);
      expect(rig.listChats(), isEmpty);

      rig.taskRefusal.problem = null;
      await tapRowButton(tester, scenario, _askLabel);
      expect(find.text(refusal.explanation), findsNothing);
      expect(rig.listChats().length, 1);
    }
  });

  testWidgets('test_send_typed_message_property_reaches_the_shown_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731504);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsScreenRig rig = await openRandomRequirementsScreen(
        tester,
        random,
      );
      await tapBoardButton(tester, _startChatLabel);
      final Run firstChat = rig.listChats().single;
      final String message = 'say ${randomScenario(random, number: i).name}';
      final ExplainedRefusal refusal = randomExplainedRefusal(random);

      rig.chatRefusal.problem = refusal.problem;
      await _sendTyped(tester, message);
      expect(find.byType(ActionRefusalDialog), findsOneWidget);
      expect(find.textContaining(refusal.explanation), findsOneWidget);
      await tapBoardButton(tester, 'Close');
      expect(rig.listMessages(firstChat), isEmpty);
      expect(_readTypedText(tester), message);

      rig.chatRefusal.problem = null;
      await _tapSend(tester);
      expect(rig.listMessages(firstChat), <String>[message]);
      expect(_readTypedText(tester), isEmpty);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_start_chat_property_a_refusal_starts_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731505);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsScreenRig rig = await openRandomRequirementsScreen(
        tester,
        random,
      );
      final ExplainedRefusal refusal = randomExplainedRefusal(random);
      rig.taskRefusal.problem = refusal.problem;

      await tapBoardButton(tester, _startChatLabel);
      expect(find.textContaining(refusal.explanation), findsOneWidget);
      await tapBoardButton(tester, 'Close');

      expect(rig.listChats(), isEmpty);
      expect(_findInChat(find.byType(ChatComposer)), findsNothing);
      expect(find.text(_startChatLabel), findsOneWidget);
    }
  });

  testWidgets('test_build_property_reopening_shows_the_kept_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731506);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final (RequirementsScreenRig rig, Completer<void> hold) =
          await _openScreenHoldingTaskStarts(tester, random);
      await tapBoardButton(tester, _startChatLabel);
      await tester.pumpWidget(const SizedBox.shrink());
      hold.complete();
      await pumpFrames(tester);
      expect(tester.takeException(), isNull);

      await openRequirementsApp(
        tester,
        random: random,
        rig: rig,
        route: requirementsRoute,
      );
      expect(_findInChat(find.byType(ChatComposer)), findsOneWidget);

      await rig.deleteChat(rig.listChats().single);
      await pumpFrames(tester);
      expect(tester.takeException(), isNull);
      expect(_findInChat(find.byType(ChatComposer)), findsNothing);
      expect(find.byType(ProjectRequirementsScreen), findsOneWidget);
    }
  });
}
