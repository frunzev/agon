import 'package:agent_orchestration/features/tasks/run_task/message_steps.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';

const String _agentSpeechPrefix = 'Said: ';
const String _startNoticePrefix = 'Agent started, session ';
const String _finishNotice = 'Finished';

bool _isEngineNotice(LogLine line) {
  final bool saysStartOrFinish =
      line.text.startsWith(_startNoticePrefix) || line.text == _finishNotice;
  return line.toolActivity == null && saysStartOrFinish;
}

Map<int, int> _pairOutputsWithCalls(List<LogLine> lines) {
  final Map<int, int> outputPositionByCall = <int, int>{};
  final Map<String, List<int>> unansweredCallsById = <String, List<int>>{};

  for (int position = 0; position < lines.length; position += 1) {
    final ToolActivity? activity = lines[position].toolActivity;
    if (activity == null || activity.callId.isEmpty) {
      continue;
    }

    final List<int> unansweredCalls = unansweredCallsById.putIfAbsent(
      activity.callId,
      () => <int>[],
    );
    switch (activity) {
      case ToolCall():
        unansweredCalls.add(position);
      case ToolOutput():
        if (unansweredCalls.isNotEmpty) {
          outputPositionByCall[unansweredCalls.removeAt(0)] = position;
        }
    }
  }
  return outputPositionByCall;
}

StepConversationEntry _describeUntooledLine(LogLine line) {
  if (line.text.startsWith(_agentSpeechPrefix)) {
    return AgentSpeechEntry(
      line: line,
      speech: line.text.substring(_agentSpeechPrefix.length),
    );
  }
  return PlainLogEntry(line: line);
}

ToolAnswer? _findAnswer(List<LogLine> lines, int? outputPosition) {
  if (outputPosition == null) {
    return null;
  }
  final LogLine outputLine = lines[outputPosition];
  final ToolOutput output = outputLine.toolActivity! as ToolOutput;
  return ToolAnswer(line: outputLine, output: output);
}

List<StepConversationEntry> _describeStepLines(List<LogLine> lines) {
  final Map<int, int> outputPositionByCall = _pairOutputsWithCalls(lines);
  final Set<int> answerPositions = outputPositionByCall.values.toSet();
  final List<StepConversationEntry> entries = <StepConversationEntry>[];

  for (int position = 0; position < lines.length; position += 1) {
    final LogLine line = lines[position];
    final ToolActivity? activity = line.toolActivity;
    switch (activity) {
      case null:
        entries.add(_describeUntooledLine(line));
      case ToolCall():
        entries.add(
          ToolCallEntry(
            line: line,
            call: activity,
            answer: _findAnswer(lines, outputPositionByCall[position]),
          ),
        );
      case ToolOutput():
        if (!answerPositions.contains(position)) {
          entries.add(
            LoneToolOutputEntry(
              answer: ToolAnswer(line: line, output: activity),
            ),
          );
        }
    }
  }
  return entries;
}

bool _isRepeatedInLog(Run run, ChatMessage message) {
  for (final LogLine line in run.log) {
    if (line.text == message.text) {
      return true;
    }
  }
  return false;
}

StepConversationEntry? _describeChatMessage(Run run, ChatMessage message) {
  switch (message.author) {
    case ChatAuthor.you:
      return PersonMessageEntry(message: message);
    case ChatAuthor.tool:
      if (_isRepeatedInLog(run, message)) {
        return null;
      }
      return ToolNoteEntry(message: message);
    case ChatAuthor.agent:
      return null;
  }
}

List<StepConversationEntry> _listChatEntries({
  required Run run,
  required RunStep step,
  required List<ChatMessage> messages,
}) {
  final List<StepConversationEntry> entries = <StepConversationEntry>[];
  for (final ChatMessage message in messages) {
    final StepConversationEntry? entry = _describeChatMessage(run, message);
    if (entry == null) {
      continue;
    }
    final RunStep messageStep = findStepOfMessage(run: run, message: message);
    if (messageStep.name == step.name) {
      entries.add(entry);
    }
  }
  return entries;
}

List<StepConversationEntry> _mergeInTimeOrder(
  List<StepConversationEntry> logEntries,
  List<StepConversationEntry> messageEntries,
) {
  final List<StepConversationEntry> merged = <StepConversationEntry>[];
  int logIndex = 0;
  int messageIndex = 0;

  while (logIndex < logEntries.length &&
      messageIndex < messageEntries.length) {
    final StepConversationEntry logEntry = logEntries[logIndex];
    final StepConversationEntry messageEntry = messageEntries[messageIndex];
    if (messageEntry.at.isBefore(logEntry.at)) {
      merged.add(messageEntry);
      messageIndex += 1;
    } else {
      merged.add(logEntry);
      logIndex += 1;
    }
  }
  merged.addAll(logEntries.sublist(logIndex));
  merged.addAll(messageEntries.sublist(messageIndex));
  return merged;
}

List<StepConversationEntry> _listEarlierRounds(RunStep step) {
  final List<StepConversationEntry> entries = <StepConversationEntry>[];
  for (int index = 0; index < step.earlierRounds.length; index += 1) {
    final EarlierRound round = step.earlierRounds[index];
    final DateTime? endedAt = round.finishedAt ?? round.startedAt;
    if (endedAt != null) {
      entries.add(
        EarlierRoundEntry(round: round, number: index + 1, at: endedAt),
      );
    }
  }
  return entries;
}

LogLine? _describeUntoldFailure({
  required RunFailure? failure,
  required RunStep step,
  required LogLine? lastLine,
}) {
  if (failure == null || failure.stepName != step.name) {
    return null;
  }
  if (lastLine == null || lastLine.isError) {
    return null;
  }
  return LogLine(
    at: step.finishedAt ?? lastLine.at,
    stepName: step.name,
    text: describeFailureLine(failure),
    isError: true,
    toolActivity: null,
  );
}

List<StepConversationEntry> buildStepConversation({
  required Run run,
  required RunStep step,
  required List<ChatMessage> messages,
}) {
  final List<LogLine> stepLines = <LogLine>[
    for (final LogLine line in run.log)
      if (line.stepName == step.name && !_isEngineNotice(line)) line,
  ];
  final LogLine? untoldFailure = _describeUntoldFailure(
    failure: run.failure,
    step: step,
    lastLine: stepLines.lastOrNull,
  );
  final List<List<StepConversationEntry>> sources =
      <List<StepConversationEntry>>[
        _describeStepLines(<LogLine>[...stepLines, ?untoldFailure]),
        _listChatEntries(run: run, step: step, messages: messages),
        _listEarlierRounds(step),
        <StepConversationEntry>[
          for (final RunNote note in run.notes) RunNoteEntry(note: note),
        ],
      ];
  return List<StepConversationEntry>.unmodifiable(
    sources.reduce(_mergeInTimeOrder),
  );
}
