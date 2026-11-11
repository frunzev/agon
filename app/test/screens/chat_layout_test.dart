import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_chat.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_run_logs.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../support/app_harness.dart';
import '../support/random_inputs.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);
const Size _tabletSize = Size(834, 1112);
const List<String> _blankCharacters = <String>[' ', '\t', '\n'];

String _randomBlankMessage(Random random) {
  final StringBuffer message = StringBuffer();
  for (int i = 0; i < random.nextInt(6); i += 1) {
    message.write(pickOne(random, _blankCharacters));
  }
  return message.toString();
}

int _countMessages(AppDependencies dependencies) {
  return dependencies.chatRepository
      .findConversation(GalleryRunIds.release42)
      .messages
      .length;
}

Finder _findButtonLabelled(String label) {
  return find.ancestor(
    of: find.text(label),
    matching: find.byType(TextButton),
  );
}

void main() {
  testWidgets('test_chat_composer_property_blank_messages_are_not_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2701);
    final AppDependencies dependencies = buildDependenciesWithConversation(
      galleryConversationReplying,
    );
    await pumpApp(
      tester,
      size: desktopSize,
      route: _runRoute,
      dependencies: dependencies,
    );
    final int messageCount = _countMessages(dependencies);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await tester.enterText(
        find.byType(TextField),
        _randomBlankMessage(random),
      );
      await tester.tap(find.text('Send'));
      await pumpFrames(tester);

      expect(_countMessages(dependencies), messageCount);
    }
  });

  testWidgets('send looks ready while the message is empty', (
    WidgetTester tester,
  ) async {
    await pumpApp(
      tester,
      size: phoneSize,
      route: _runRoute,
      dependencies: buildDependenciesWithConversation(
        galleryConversationReplying,
      ),
    );

    final TextButton send = tester.widget(_findButtonLabelled('Send'));
    expect(send.onPressed, isNotNull);
  });

  testWidgets('this run facts sit under the steps beside the chat', (
    WidgetTester tester,
  ) async {
    await pumpApp(
      tester,
      size: desktopSize,
      route: _runRoute,
      dependencies: buildDependenciesWithConversation(
        galleryConversationReplying,
      ),
    );

    final Rect steps = tester.getRect(find.text('Steps'));
    final Rect title = tester.getRect(find.text('This run'));
    final Rect firstTerm = tester.getRect(find.text('Session'));
    final Rect conversation = tester.getRect(find.byType(ConversationView));
    expect(title.top, greaterThan(steps.bottom));
    expect(firstTerm.top, greaterThan(title.bottom));
    expect(title.left, greaterThanOrEqualTo(conversation.right));
    expect(find.text('Open run'), findsNothing);
  });

  testWidgets('a short conversation starts at the top', (
    WidgetTester tester,
  ) async {
    await pumpApp(
      tester,
      size: _tabletSize,
      route: _runRoute,
      dependencies: buildDependenciesWithConversation(
        galleryConversationReplying,
      ),
    );
    await tester.tap(find.text(galleryPlanStepName));
    await pumpFrames(tester);

    final Rect conversation = tester.getRect(find.byType(ConversationView));
    final Rect firstEntry = tester.getRect(find.byType(AgentMessageView));
    expect(firstEntry.top, closeTo(conversation.top, 2));
  });
}
