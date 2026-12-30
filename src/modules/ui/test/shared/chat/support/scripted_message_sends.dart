import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/chat_composer_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const List<String> surroundingBlanks = <String>['', ' ', '\n', ' \t '];

const SubmitRefusal messageRefusal = SubmitRefusal(
  actionLabel: 'Send',
  explanation: 'The runner is offline',
);
const List<SubmitRefusal?> messageOutcomes = <SubmitRefusal?>[
  null,
  messageRefusal,
];

final class ScriptedMessageSends {
  final List<String> sentMessages = <String>[];
  final List<Completer<SubmitRefusal?>> pending =
      <Completer<SubmitRefusal?>>[];

  Future<SubmitRefusal?> send(String message) {
    sentMessages.add(message);
    final Completer<SubmitRefusal?> outcome = Completer<SubmitRefusal?>();
    pending.add(outcome);
    return outcome.future;
  }
}

String randomTypedChatMessage(Random random) {
  final String blankBefore = pickOne(random, surroundingBlanks);
  final String blankAfter = pickOne(random, surroundingBlanks);
  return '${blankBefore}message ${randomText(random)}$blankAfter';
}

Future<void> pumpScriptedComposer(
  WidgetTester tester, {
  required double width,
  required TargetPlatform platform,
  required ScriptedMessageSends sends,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableOnPlatform(
    tester,
    width: width,
    platform: platform,
    child: ChatComposer(onSend: sends.send),
  );
}

Future<void> pumpScriptedComposerAtRandomWidth(
  WidgetTester tester, {
  required Random random,
  required ScriptedMessageSends sends,
}) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  return pumpScriptedComposer(
    tester,
    width: width,
    platform: platformMeantByWidth(width),
    sends: sends,
  );
}

Finder findComposerSendButton() {
  return find.byType(ComposerButton);
}

Future<void> typeAndSendChatMessage(
  WidgetTester tester,
  String typedMessage,
) async {
  await tester.enterText(findComposerField(), typedMessage);
  await tester.pump();
  await tester.tap(findComposerSendButton());
  await tester.pump();
}

String readComposerText(WidgetTester tester) {
  return readComposerInput(tester).controller.text;
}

bool isComposerSendOffered(WidgetTester tester) {
  final ComposerButton sendButton = tester.widget<ComposerButton>(
    findComposerSendButton(),
  );
  return sendButton.onPressed != null;
}
