import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/chat_composer_harness.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/gallery_conversations.dart';
import '../../support/random_inputs.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);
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

void main() {
  testWidgets('test_chat_composer_property_blank_messages_are_not_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2701);
    final AppDependencies dependencies = buildDependenciesWithConversation(
      galleryConversationReplying,
      runId: GalleryRunIds.release42,
    );
    await pumpApp(
      tester,
      size: desktopSize,
      route: _runRoute,
      dependencies: dependencies,
    );
    final int messageCount = _countMessages(dependencies);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await tester.enterText(findComposerField(), _randomBlankMessage(random));
      await tester.pump();
      expect(findSendButton(), findsNothing);
      await tester.sendKeyEvent(LogicalKeyboardKey.enter);
      await pumpFrames(tester);

      expect(_countMessages(dependencies), messageCount);
    }
  });
}
