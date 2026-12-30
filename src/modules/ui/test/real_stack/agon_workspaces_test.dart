import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart'
    as node;
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_pairing.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspaces.dart';

const String _answerFileName = 'agon-answer.txt';
const String _agonWords = 'I open it now.';
const String _agonLastWords = 'answered the follow-up';
const String _appNoteOpening = '[Agon app]';
const String _openWorkspaceName = 'open_workspace';
const int _nameNumbers = 100000;

String _writeOpeningAnswer(node.Workspace workspace) {
  final String commands = jsonEncode(<Map<String, Object?>>[
    <String, Object?>{
      'command': _openWorkspaceName,
      'workspace_id': workspace.id.value,
    },
  ]);
  return '$_agonWords\n```agon\n$commands\n```';
}

void _planAgonAnswer(RunnerDevice runner, String answer) {
  final String quotedAnswer = jsonEncode(answer);
  File('${runner.recordsDirectory.path}/$_answerFileName')
      .writeAsStringSync(quotedAnswer.substring(1, quotedAnswer.length - 1));
}

Finder _findInAgonBox(Finder wanted) {
  return find.descendant(of: find.byType(AgonMessageBox), matching: wanted);
}

Future<void> _writeToAgon(WidgetTester tester, String message) async {
  final Finder messageField = _findInAgonBox(find.byType(TextField));
  await waitUntilShown(tester, messageField);
  await tester.enterText(messageField, message);
  await tester.pump();
  await tapWhenShown(tester, _findInAgonBox(find.byTooltip('Send')));
}

void main() {
  testWidgets(
    'test_agon_property_opening_another_workspace_keeps_the_chat',
    (WidgetTester tester) async {
      final Random random = seededRandom(8105);
      final RealStack stack = await RealStack.openWithAccount(tester);
      final RunnerDevice runner = await startPairedRunner(
        tester,
        stack: stack,
      );
      final node.Workspace otherWorkspace = await executeOnNode(
        tester,
        stack: stack,
        command: node.CreateWorkspaceCommand(
          workspaceName: 'space-${random.nextInt(_nameNumbers)}',
        ),
      );
      _planAgonAnswer(runner, _writeOpeningAnswer(otherWorkspace));
      await waitUntilShown(tester, findRailWorkspaceName(homeWorkspaceName));

      final String wish = 'Open ${otherWorkspace.name}';
      await _writeToAgon(tester, wish);
      await waitUntilShown(tester, findRailWorkspaceName(otherWorkspace.name));
      await waitUntilTrue(
        tester,
        description: 'Agon to hear what the app did',
        isReached: () => runner.hasRecord(resumedFileName),
      );
      await waitUntilShown(tester, find.text(_agonLastWords));

      final String heardByAgon = runner.readRecord(resumedFileName);
      expect(heardByAgon, contains(_appNoteOpening));
      expect(heardByAgon, contains(_openWorkspaceName));
      expect(find.text(wish), findsOneWidget);
      expect(find.text(_agonWords), findsOneWidget);
      expect(find.textContaining(_appNoteOpening), findsNothing);
      expect(findRailWorkspaceName(homeWorkspaceName), findsNothing);
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
