import 'dart:convert';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

const String ranCommandPrefix = 'Ran ';
const String deniedCommandPrefix = 'You denied ';
const String neverAllowedCommandPrefix = 'Never allowed ';

Object? _readInputFields(String input) {
  try {
    return jsonDecode(input);
  } on FormatException {
    return null;
  }
}

bool _isSameInput({required String asked, required String called}) {
  if (asked == called) {
    return true;
  }

  final Object? fields = _readInputFields(called);
  if (fields is! Map<String, Object?>) {
    return false;
  }
  return fields.containsValue(asked) || jsonEncode(fields) == asked;
}

bool _asksFor(ApprovalAction action, ToolActivity? activity) {
  return action is RunCommandAction &&
      activity is ToolCall &&
      action.tool == activity.toolName &&
      _isSameInput(asked: action.command, called: activity.input);
}

Map<LogLine, ApprovalRequest> _pairCallsWithQuestions({
  required Run run,
  required List<ApprovalRequest> approvals,
}) {
  final List<ApprovalRequest> newestQuestionsFirst = <ApprovalRequest>[
    for (final ApprovalRequest approval in approvals)
      if (approval.runId == run.id) approval,
  ];
  newestQuestionsFirst.sort(
    (ApprovalRequest one, ApprovalRequest other) =>
        other.requestedAt.compareTo(one.requestedAt),
  );

  final Map<LogLine, ApprovalRequest> questionByCall =
      Map<LogLine, ApprovalRequest>.identity();
  for (final LogLine line in run.log.reversed) {
    final int questionPlace = newestQuestionsFirst.indexWhere(
      (ApprovalRequest question) =>
          _asksFor(question.action, line.toolActivity),
    );
    if (questionPlace >= 0) {
      questionByCall[line] = newestQuestionsFirst.removeAt(questionPlace);
    }
  }
  return questionByCall;
}

String? _findRefusalPrefix(ApprovalRequest? question) {
  if (question == null) {
    return null;
  }
  if (question.isWithdrawn) {
    return neverAllowedCommandPrefix;
  }
  final bool isDenied = question.decision?.decision == ApprovalDecision.denied;
  return isDenied ? deniedCommandPrefix : null;
}

LogLine _writeRefusedLine(
  LogLine line, {
  required ToolCall call,
  required String refusalPrefix,
}) {
  final String refusedText = line.text.startsWith(ranCommandPrefix)
      ? line.text.substring(ranCommandPrefix.length)
      : call.toolName;
  return LogLine(
    at: line.at,
    stepName: line.stepName,
    text: '$refusalPrefix$refusedText',
    isError: false,
    toolActivity: null,
  );
}

Conversation hideNotesOfLog({
  required Run run,
  required Conversation conversation,
}) {
  final Set<String> loggedTexts = <String>{
    for (final LogLine line in run.log) line.text,
  };
  return Conversation(
    messages: <ChatMessage>[
      for (final ChatMessage message in conversation.messages)
        if (message.author != ChatAuthor.tool ||
            !loggedTexts.contains(message.text))
          message,
    ],
    linkLostAt: conversation.linkLostAt,
    agentActivity: conversation.agentActivity,
  );
}

Run correctCommandLines({
  required Run run,
  required List<ApprovalRequest> approvals,
}) {
  final Map<LogLine, ApprovalRequest> questionByCall = _pairCallsWithQuestions(
    run: run,
    approvals: approvals,
  );
  final Set<String> refusedCallIds = <String>{};
  final List<LogLine> correctedLog = <LogLine>[];

  for (final LogLine line in run.log) {
    final ToolActivity? activity = line.toolActivity;
    final ApprovalRequest? question = questionByCall[line];
    final bool isWaiting = question != null && question.isPending;
    final bool answersRefusedCall =
        activity is ToolOutput && refusedCallIds.contains(activity.callId);
    if (isWaiting || answersRefusedCall) {
      continue;
    }

    final String? refusalPrefix = _findRefusalPrefix(question);
    if (refusalPrefix != null && activity is ToolCall) {
      refusedCallIds.add(activity.callId);
      correctedLog.add(
        _writeRefusedLine(line, call: activity, refusalPrefix: refusalPrefix),
      );
      continue;
    }
    correctedLog.add(line);
  }
  return run.withLog(correctedLog);
}
