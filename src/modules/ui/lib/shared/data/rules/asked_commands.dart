import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

const String ranCommandPrefix = 'Ran ';
const String deniedCommandPrefix = 'You denied ';
const String neverAllowedCommandPrefix = 'Never allowed ';

typedef _Question = ({RunCommandAction action, ApprovalRequest approval});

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

bool _asksFor(RunCommandAction action, ToolActivity? activity) {
  return activity is ToolCall &&
      action.tool == activity.toolName &&
      _isSameInput(asked: action.command, called: activity.input);
}

List<_Question> _listCommandQuestions(
  RunId runId,
  List<ApprovalRequest> approvals,
) {
  return <_Question>[
    for (final ApprovalRequest approval in approvals)
      if (approval.runId == runId)
        if (approval.action case final RunCommandAction action)
          (action: action, approval: approval),
  ]..sort(
    (_Question one, _Question other) =>
        one.approval.requestedAt.compareTo(other.approval.requestedAt),
  );
}

Map<LogLine, ApprovalRequest> _pairCallsWithQuestions({
  required Run run,
  required List<ApprovalRequest> approvals,
}) {
  final Map<LogLine, ApprovalRequest> questionByCall =
      Map<LogLine, ApprovalRequest>.identity();
  List<_Question> questions = _listCommandQuestions(run.id, approvals);
  while (questions.isNotEmpty) {
    final RunCommandAction action = questions.first.action;
    final List<ApprovalRequest> sameQuestions = <ApprovalRequest>[];
    final List<_Question> otherQuestions = <_Question>[];
    for (final _Question question in questions) {
      if (question.action.tool == action.tool &&
          question.action.command == action.command) {
        sameQuestions.add(question.approval);
      } else {
        otherQuestions.add(question);
      }
    }
    questions = otherQuestions;

    final List<LogLine> calls = <LogLine>[
      for (final LogLine line in run.log)
        if (!questionByCall.containsKey(line) &&
            _asksFor(action, line.toolActivity))
          line,
    ];
    questionByCall.addAll(_pairNearest(calls, sameQuestions));
  }
  return questionByCall;
}

Map<LogLine, ApprovalRequest> _pairNearest(
  List<LogLine> calls,
  List<ApprovalRequest> questions,
) {
  final Map<LogLine, ApprovalRequest> questionByCall =
      Map<LogLine, ApprovalRequest>.identity();
  int questionsLeft = min(calls.length, questions.length);
  int firstFree = 0;
  for (final ApprovalRequest question in questions.skip(
    questions.length - questionsLeft,
  )) {
    int nearest = firstFree;
    for (
      int place = firstFree + 1;
      place <= calls.length - questionsLeft;
      place += 1
    ) {
      final bool isNearer =
          _measureGap(calls[place], question) <
          _measureGap(calls[nearest], question);
      nearest = isNearer ? place : nearest;
    }
    questionByCall[calls[nearest]] = question;
    firstFree = nearest + 1;
    questionsLeft -= 1;
  }
  return questionByCall;
}

Duration _measureGap(LogLine call, ApprovalRequest question) {
  return call.at.difference(question.requestedAt).abs();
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
