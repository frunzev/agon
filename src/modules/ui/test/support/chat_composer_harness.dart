import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'widget_harness.dart';

Finder findComposerField() {
  return find.descendant(
    of: find.byType(ChatComposer),
    matching: find.byType(TextField),
  );
}

Finder findSendButton() => find.byTooltip(sendMessageLabel);

Future<void> tapSendButton(WidgetTester tester) async {
  await tester.ensureVisible(findSendButton());
  await tester.tap(findSendButton());
  await pumpFrames(tester);
}

Future<void> sendInComposer(WidgetTester tester, String message) async {
  await tester.enterText(findComposerField(), message);
  await tester.pump();
  await tapSendButton(tester);
}

EditableText readComposerInput(WidgetTester tester) {
  return tester.widget(
    find.descendant(
      of: find.byType(ChatComposer),
      matching: find.byType(EditableText),
    ),
  );
}

Future<void> pumpComposer(
  WidgetTester tester, {
  required TargetPlatform platform,
  required double width,
  required List<String> sentMessages,
}) async {
  await pumpScrollableOnPlatform(
    tester,
    width: width,
    platform: platform,
    child: ChatComposer(
      onSend: (String message) async {
        sentMessages.add(message);
        return null;
      },
    ),
  );
}
