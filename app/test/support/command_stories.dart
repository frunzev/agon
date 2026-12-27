import 'dart:math';

import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';

import '../requirements/live_task_world.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'random_inputs.dart';

const String _shellTool = 'Bash';
const int _largestCallCount = 8;
const RunId _otherRunId = RunId('run-of-another-task');
const List<String> _commands = <String>[
  'npm test',
  'git push',
  'rm -rf build',
];
const List<_CommandFate> _askedFates = <_CommandFate>[
  _CommandFate.approved,
  _CommandFate.waiting,
  _CommandFate.denied,
];

enum _CommandFate { neverAsked, approved, waiting, denied }

typedef ShownLine = ({DateTime at, String text});

typedef ToldRun = ({
  Task task,
  Run run,
  List<ApprovalRequest> approvals,
  List<ShownLine> trueLines,
});

typedef _Call = ({String callId, String command, DateTime at});

LogLine _writeCall(String stepName, _Call call) {
  return LogLine(
    at: call.at,
    stepName: stepName,
    text: 'Ran ${call.command}',
    isError: false,
    toolActivity: ToolCall(
      callId: call.callId,
      toolName: _shellTool,
      input: call.command,
      fileChanges: const <FileChange>[],
    ),
  );
}

LogLine _writeAnswer(String stepName, _Call call) {
  return LogLine(
    at: call.at,
    stepName: stepName,
    text: 'answer of ${call.callId}',
    isError: false,
    toolActivity: ToolOutput(callId: call.callId, text: ''),
  );
}

SignedDecision? _decide(_CommandFate fate) {
  if (fate == _CommandFate.waiting) {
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
      tool: _shellTool,
      summary: 'Run ${call.command}',
      command: call.command,
    ),
    requestedBy: GalleryDeviceIds.officeServer,
    requestedAt: call.at,
    decision: _decide(fate),
  );
}

ToldRun randomToldRun(Random random) {
  final Task task = buildLiveTask(
    title: 'Task ${randomText(random)}',
    status: TaskStatus.running,
  );
  final Run run = buildLiveRun(task, StepStatus.running);
  final String stepName = run.steps.single.name;
  final Set<String> freeCommands = <String>{
    for (final String command in _commands)
      if (random.nextBool()) command,
  };
  final List<LogLine> log = <LogLine>[];
  final List<ApprovalRequest> approvals = <ApprovalRequest>[];
  final List<ShownLine> trueLines = <ShownLine>[];
  final int callCount = 1 + random.nextInt(_largestCallCount);

  for (int index = 0; index < callCount; index += 1) {
    final String command = pickOne(random, _commands);
    final _Call call = (
      callId: 'call-$index',
      command: command,
      at: galleryNow.subtract(Duration(minutes: callCount - index)),
    );
    final _CommandFate fate = freeCommands.contains(command)
        ? _CommandFate.neverAsked
        : pickOne(random, _askedFates);

    final LogLine callLine = _writeCall(stepName, call);
    final LogLine answerLine = _writeAnswer(stepName, call);
    log.add(callLine);
    if (fate != _CommandFate.waiting) {
      log.add(answerLine);
    }
    if (fate != _CommandFate.neverAsked) {
      approvals.add(_askFor(run.id, call, fate));
    }
    approvals.add(_askFor(_otherRunId, call, pickOne(random, _askedFates)));

    switch (fate) {
      case _CommandFate.neverAsked || _CommandFate.approved:
        trueLines.add((at: call.at, text: callLine.text));
        trueLines.add((at: call.at, text: answerLine.text));
      case _CommandFate.denied:
        trueLines.add((at: call.at, text: 'You denied $command'));
      case _CommandFate.waiting:
        break;
    }
  }
  approvals.shuffle(random);
  return (
    task: task,
    run: run.withLog(log),
    approvals: approvals,
    trueLines: trueLines,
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

List<ShownLine> listLogTexts(Run run) {
  return <ShownLine>[
    for (final LogLine line in run.log) (at: line.at, text: line.text),
  ];
}
