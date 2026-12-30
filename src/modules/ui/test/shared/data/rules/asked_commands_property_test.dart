import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/asked_commands.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/command_stories.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_hide_notes_of_log_property_only_repeated_notes_go', () {
    final Random random = seededRandom(601303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToldRun told = randomToldRun(random);
      final Run otherRun = randomToldRun(random).run;
      final Set<String> loggedTexts = <String>{
        for (final LogLine line in told.run.log) line.text,
      };
      final List<ChatMessage> newMessages = <ChatMessage>[
        for (final LogLine line in told.run.log)
          repeatLine(line, ChatAuthor.you),
        for (final LogLine line in otherRun.log)
          if (!loggedTexts.contains(line.text))
            repeatLine(line, ChatAuthor.tool),
      ];
      final List<ChatMessage> messages = <ChatMessage>[
        ...newMessages,
        for (final LogLine line in told.run.log)
          repeatLine(line, ChatAuthor.tool),
      ];

      final Conversation shown = hideNotesOfLog(
        run: told.run,
        conversation: Conversation(
          messages: messages,
          linkLostAt: null,
          agentActivity: AgentActivity.replying,
        ),
      );

      expect(shown.messages, newMessages);
      expect(shown.agentActivity, AgentActivity.replying);
    }
  });

  test('test_correct_command_lines_property_only_what_ran_says_so', () {
    final Random random = seededRandom(601301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToldRun told = randomToldRun(random);

      final Run corrected = correctCommandLines(
        run: told.run,
        approvals: told.approvals,
      );

      expect(listLogTexts(corrected), told.trueLines);
      for (final LogLine line in corrected.log) {
        expect(line.stepName, told.run.steps.single.name);
      }
    }
  });

  test('test_correct_command_lines_property_no_question_changes_nothing', () {
    final Random random = seededRandom(601302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToldRun told = randomToldRun(random);

      final Run corrected = correctCommandLines(
        run: told.run,
        approvals: const <ApprovalRequest>[],
      );

      expect(corrected.log, told.run.log);
    }
  });
}
