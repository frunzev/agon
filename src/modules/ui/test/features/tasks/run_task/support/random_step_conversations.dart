import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

import '../../../../shared/bridge/support/hostile_texts.dart';
import '../../../../shared/data/models/support/random_tool_activities.dart';
import '../../../../support/random_inputs.dart';
import 'timed_run_steps.dart';

const String agentSpeechPrefix = 'Said: ';
const List<String> _callIdPool = <String>['', 'toolu_a', 'toolu_b', 'toolu_c'];
const int _largestLineCount = 14;
const int _largestMessageCount = 5;
const int _largestSecondsApart = 90;

typedef ConversationScene = ({Run run, List<ChatMessage> messages});

ToolActivity? _randomPooledActivity(Random random) {
  final String callId = pickOne(random, _callIdPool);
  return switch (random.nextInt(4)) {
    0 => null,
    1 || 2 => randomToolCall(random, callId: callId),
    _ => randomToolOutput(random, callId: callId),
  };
}

String _randomLineText(Random random) {
  if (random.nextInt(3) == 0) {
    return '$agentSpeechPrefix${randomHostileText(random)}';
  }
  return randomHostileText(random);
}

List<DateTime> _randomRisingMoments(Random random, int count) {
  final List<DateTime> moments = <DateTime>[];
  DateTime cursor = timelineStart;
  for (int i = 0; i < count; i += 1) {
    cursor = cursor.add(
      Duration(seconds: random.nextInt(_largestSecondsApart)),
    );
    moments.add(cursor);
  }
  return moments;
}

ConversationScene randomConversationScene(Random random) {
  final int stepCount = 1 + random.nextInt(largestTimedStepCount);
  final Run timedRun = buildTimedRun(
    steps: buildStepsOverSpans(randomConsecutiveSpans(random, stepCount)),
    status: randomRunStatus(random),
  );
  final List<String> stepNames = <String>[
    for (final RunStep step in timedRun.steps) step.name,
    randomHostileText(random),
  ];
  final int lineCount = random.nextInt(_largestLineCount);
  final List<DateTime> lineMoments = _randomRisingMoments(random, lineCount);
  final List<LogLine> log = <LogLine>[
    for (final DateTime at in lineMoments)
      LogLine(
        at: at,
        stepName: pickOne(random, stepNames),
        text: _randomLineText(random),
        isError: random.nextBool(),
        toolActivity: _randomPooledActivity(random),
      ),
  ];
  final int messageCount = random.nextInt(_largestMessageCount);
  final List<ChatMessage> messages = <ChatMessage>[
    for (final DateTime at in _randomRisingMoments(random, messageCount))
      ChatMessage(
        at: at,
        author: pickOne(random, ChatAuthor.values),
        text: randomHostileText(random),
        isError: random.nextBool(),
        waitingToSend: random.nextBool(),
        forStep: random.nextBool() ? pickOne(random, stepNames) : null,
      ),
  ];
  final Run run = Run(
    id: timedRun.id,
    taskId: timedRun.taskId,
    number: timedRun.number,
    status: timedRun.status,
    steps: timedRun.steps,
    log: log,
    chat: messages,
    failure: null,
    link: timedRun.link,
    linkLostAt: null,
    agentSession: null,
    worktreeBranch: null,
    startedBy: timedRun.startedBy,
    startedAt: timedRun.startedAt,
    finishedAt: null,
    notes: const <RunNote>[],
  );
  return (run: run, messages: messages);
}

List<LogLine> listShownLines(List<StepConversationEntry> entries) {
  final List<LogLine> lines = <LogLine>[];
  for (final StepConversationEntry entry in entries) {
    switch (entry) {
      case AgentSpeechEntry():
        lines.add(entry.line);
      case PlainLogEntry():
        lines.add(entry.line);
      case ToolCallEntry():
        lines.add(entry.line);
        final ToolAnswer? answer = entry.answer;
        if (answer != null) {
          lines.add(answer.line);
        }
      case LoneToolOutputEntry():
        lines.add(entry.answer.line);
      case PersonMessageEntry():
        break;
      case ToolNoteEntry():
        break;
      case EarlierRoundEntry():
        break;
      case RunNoteEntry():
        break;
    }
  }
  return lines;
}

List<ChatMessage> listShownMessages(List<StepConversationEntry> entries) {
  final List<ChatMessage> messages = <ChatMessage>[];
  for (final StepConversationEntry entry in entries) {
    if (entry is PersonMessageEntry) {
      messages.add(entry.message);
    }
    if (entry is ToolNoteEntry) {
      messages.add(entry.message);
    }
  }
  return messages;
}

bool isRepeatedInLog(Run run, ChatMessage message) {
  for (final LogLine line in run.log) {
    if (line.text == message.text) {
      return true;
    }
  }
  return false;
}

bool isShownInConversation(Run run, ChatMessage message) {
  switch (message.author) {
    case ChatAuthor.you:
      return true;
    case ChatAuthor.tool:
      return !isRepeatedInLog(run, message);
    case ChatAuthor.agent:
      return false;
  }
}
