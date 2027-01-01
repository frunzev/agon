import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

import '../requirements/live_task_world.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'random_inputs.dart';

const int _largestCallCount = 8;
const Duration _questionDelay = Duration(seconds: 20);
const RunId _otherRunId = RunId('run-of-another-task');
const String _answerOpening = 'answer of ';
const String _deniedOpening = 'You denied ';
const String _neverAllowedOpening = 'Never allowed ';
const String _fetchedAddress = 'https://docs.example/login';
const String _noteTool = 'mcp__notes__search';
const Map<String, Object?> _noteInput = <String, Object?>{
  'count': 3,
  'query': 'login',
};
const JsonEncoder _logEncoder = JsonEncoder.withIndent('  ');
const List<_CommandFate> _askedFates = <_CommandFate>[
  _CommandFate.approved,
  _CommandFate.waiting,
  _CommandFate.denied,
  _CommandFate.neverAllowed,
];

enum _CommandFate { neverAsked, approved, waiting, denied, neverAllowed }

typedef ShownLine = ({DateTime at, String text});

typedef ToldRun = ({
  Task task,
  Run run,
  List<ApprovalRequest> approvals,
  List<ShownLine> trueLines,
});

typedef ToolUse = ({
  String tool,
  String input,
  String asked,
  String doneText,
  String deniedText,
  String neverAllowedText,
});

typedef _Call = ({String callId, ToolUse use, DateTime at});

typedef _ToldCall = ({ToolUse use, _CommandFate fate});

final List<ToolUse> _uses = <ToolUse>[
  _useShell('npm test'),
  _useShell('git push'),
  _useShell('rm -rf build'),
  (
    tool: 'WebFetch',
    input: _logEncoder.convert(const <String, Object?>{
      'prompt': 'How does the login work?',
      'url': _fetchedAddress,
    }),
    asked: _fetchedAddress,
    doneText: 'Fetched $_fetchedAddress',
    deniedText: '${_deniedOpening}WebFetch',
    neverAllowedText: '${_neverAllowedOpening}WebFetch',
  ),
  (
    tool: _noteTool,
    input: _logEncoder.convert(_noteInput),
    asked: jsonEncode(_noteInput),
    doneText: 'Used $_noteTool',
    deniedText: '$_deniedOpening$_noteTool',
    neverAllowedText: '$_neverAllowedOpening$_noteTool',
  ),
];

ToolUse _useShell(String command) {
  return (
    tool: 'Bash',
    input: command,
    asked: command,
    doneText: 'Ran $command',
    deniedText: '$_deniedOpening$command',
    neverAllowedText: '$_neverAllowedOpening$command',
  );
}

LogLine _writeCall(String stepName, _Call call) {
  return LogLine(
    at: call.at,
    stepName: stepName,
    text: call.use.doneText,
    isError: false,
    toolActivity: ToolCall(
      callId: call.callId,
      toolName: call.use.tool,
      input: call.use.input,
      fileChanges: const <FileChange>[],
    ),
  );
}

LogLine _writeAnswer(String stepName, _Call call) {
  return LogLine(
    at: call.at,
    stepName: stepName,
    text: '$_answerOpening${call.callId}',
    isError: false,
    toolActivity: ToolOutput(callId: call.callId, text: ''),
  );
}

SignedDecision? _decide(_CommandFate fate) {
  if (fate == _CommandFate.waiting || fate == _CommandFate.neverAllowed) {
    return null;
  }
  return SignedDecision(
    decision: fate == _CommandFate.denied
        ? ApprovalDecision.denied
        : ApprovalDecision.approved,
    signature: const <int>[0],
  );
}

ApprovalRequest _askFor(RunId runId, _Call call, _CommandFate fate) {
  return ApprovalRequest(
    id: ApprovalId('${runId.value}-${call.callId}'),
    runId: runId,
    action: RunCommandAction(
      tool: call.use.tool,
      summary: 'Run ${call.use.asked}',
      command: call.use.asked,
    ),
    requestedBy: GalleryDeviceIds.officeServer,
    requestedAt: call.at.add(_questionDelay),
    decision: _decide(fate),
    isWithdrawn: fate == _CommandFate.neverAllowed,
  );
}

ToldRun _tellRun(Task task, List<_ToldCall> calls) {
  final Run run = buildLiveRun(task, StepStatus.running);
  final String stepName = run.steps.single.name;
  final List<LogLine> log = <LogLine>[];
  final List<ApprovalRequest> approvals = <ApprovalRequest>[];
  final List<ShownLine> trueLines = <ShownLine>[];

  for (final (int index, _ToldCall told) in calls.indexed) {
    final _Call call = (
      callId: 'call-$index',
      use: told.use,
      at: galleryNow.subtract(Duration(minutes: calls.length - index)),
    );
    final LogLine callLine = _writeCall(stepName, call);
    final LogLine answerLine = _writeAnswer(stepName, call);
    log.add(callLine);
    if (told.fate != _CommandFate.waiting) {
      log.add(answerLine);
    }
    if (told.fate != _CommandFate.neverAsked) {
      approvals.add(_askFor(run.id, call, told.fate));
    }

    switch (told.fate) {
      case _CommandFate.neverAsked || _CommandFate.approved:
        trueLines.add((at: call.at, text: callLine.text));
        trueLines.add((at: call.at, text: answerLine.text));
      case _CommandFate.denied:
        trueLines.add((at: call.at, text: told.use.deniedText));
      case _CommandFate.neverAllowed:
        trueLines.add((at: call.at, text: told.use.neverAllowedText));
      case _CommandFate.waiting:
        break;
    }
  }
  return (
    task: task,
    run: run.withLog(log),
    approvals: approvals,
    trueLines: trueLines,
  );
}

_ToldCall _randomCall(Random random, Set<ToolUse> freeUses) {
  final ToolUse use = pickOne(random, _uses);
  final _CommandFate fate = freeUses.contains(use)
      ? _CommandFate.neverAsked
      : pickOne(random, _CommandFate.values);
  return (use: use, fate: fate);
}

ApprovalRequest _askInAnotherRun(Random random, ToolUse use) {
  final _Call call = (callId: use.asked, use: use, at: galleryNow);
  return _askFor(_otherRunId, call, pickOne(random, _askedFates));
}

ToldRun randomToldRun(Random random) {
  final Task task = buildLiveTask(
    title: 'Task ${randomText(random)}',
    status: TaskStatus.running,
  );
  final Set<ToolUse> freeUses = <ToolUse>{
    for (final ToolUse use in _uses)
      if (random.nextBool()) use,
  };
  final int callCount = 1 + random.nextInt(_largestCallCount);
  final ToldRun told = _tellRun(task, <_ToldCall>[
    for (int index = 0; index < callCount; index += 1)
      _randomCall(random, freeUses),
  ]);

  final List<ApprovalRequest> approvals = <ApprovalRequest>[
    ...told.approvals,
    for (final ToolUse use in _uses) _askInAnotherRun(random, use),
  ];
  approvals.shuffle(random);
  return (
    task: told.task,
    run: told.run,
    approvals: approvals,
    trueLines: told.trueLines,
  );
}

ToldRun _tellCommand({
  required String taskTitle,
  required String command,
  required _CommandFate fate,
}) {
  final Task task = buildLiveTask(
    title: taskTitle,
    status: TaskStatus.running,
  );
  return _tellRun(task, <_ToldCall>[(use: _useShell(command), fate: fate)]);
}

ToldRun tellDecidedCommand({
  required String taskTitle,
  required String command,
  required ApprovalDecision decision,
}) {
  return _tellCommand(
    taskTitle: taskTitle,
    command: command,
    fate: decision == ApprovalDecision.denied
        ? _CommandFate.denied
        : _CommandFate.approved,
  );
}

ToldRun tellWaitingCommand({
  required String taskTitle,
  required String command,
}) {
  return _tellCommand(
    taskTitle: taskTitle,
    command: command,
    fate: _CommandFate.waiting,
  );
}

ChatMessage repeatLine(LogLine line, ChatAuthor author) {
  return ChatMessage(
    at: line.at,
    author: author,
    text: line.text,
    isError: false,
    waitingToSend: false,
  );
}

String? findLastDoneText(ToldRun told) {
  for (final ShownLine line in told.trueLines.reversed) {
    final bool isDone =
        !line.text.startsWith(_answerOpening) &&
        !line.text.startsWith(_deniedOpening) &&
        !line.text.startsWith(_neverAllowedOpening);
    if (isDone) {
      return line.text;
    }
  }
  return null;
}

List<ShownLine> listLogTexts(Run run) {
  return <ShownLine>[
    for (final LogLine line in run.log) (at: line.at, text: line.text),
  ];
}
