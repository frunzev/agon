import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';

const String ranCommandPrefix = 'Ran ';
const String deniedCommandPrefix = 'You denied ';

bool _asksFor(ApprovalAction action, ToolActivity? activity) {
  return action is RunCommandAction &&
      activity is ToolCall &&
      action.tool == activity.toolName &&
      action.command == activity.input;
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

LogLine _writeDeniedLine(LogLine line) {
  return LogLine(
    at: line.at,
    stepName: line.stepName,
    text: line.text.replaceFirst(ranCommandPrefix, deniedCommandPrefix),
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
  final Set<String> deniedCallIds = <String>{};
  final List<LogLine> correctedLog = <LogLine>[];

  for (final LogLine line in run.log) {
    final ToolActivity? activity = line.toolActivity;
    final ApprovalRequest? question = questionByCall[line];
    final bool isWaiting = question != null && question.isPending;
    final bool answersDeniedCall =
        activity is ToolOutput && deniedCallIds.contains(activity.callId);
    if (isWaiting || answersDeniedCall) {
      continue;
    }

    final bool isDenied =
        question?.decision?.decision == ApprovalDecision.denied;
    if (isDenied && activity is ToolCall) {
      deniedCallIds.add(activity.callId);
      correctedLog.add(_writeDeniedLine(line));
      continue;
    }
    correctedLog.add(line);
  }
  return run.withLog(correctedLog);
}
