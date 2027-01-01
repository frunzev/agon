import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/run_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../support/hostile_texts.dart';
import '../support/random_run_json.dart';
import '../support/simple_command_properties.dart';
import 'support/command_reply_properties.dart';
import 'support/list_reply_properties.dart';
import 'support/modelled_command_properties.dart';
import 'support/single_field_commands.dart';

const int _firstMemberSeed = 6066000;
const int _firstObjectReplySeed = 6067000;
const int _firstListReplySeed = 6068000;
const int _cancelReplySeed = 6069000;
const int _retryReplySeed = 6069100;

const List<ModelledCommandRow> _runCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'list_runs_command',
    commandName: 'list_runs',
    build: _buildListRuns,
  ),
  ModelledCommandRow(
    typeName: 'show_run_command',
    commandName: 'show_run',
    build: _buildShowRun,
  ),
  ModelledCommandRow(
    typeName: 'cancel_run_command',
    commandName: 'cancel_run',
    build: _buildCancelRun,
  ),
  ModelledCommandRow(
    typeName: 'retry_run_command',
    commandName: 'retry_run',
    build: _buildRetryRun,
  ),
  ModelledCommandRow(
    typeName: 'send_chat_message_command',
    commandName: 'send_chat_message',
    build: _buildSendChatMessage,
  ),
];

const List<ReplyRow> _objectReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'show_run_command',
    commandName: 'show_run',
    buildObjectJson: randomRunViewJson,
    requiredFields: <String>['run', 'progress', 'link'],
  ),
  ReplyRow(
    typeName: 'send_chat_message_command',
    commandName: 'send_chat_message',
    buildObjectJson: randomChatMessageJson,
    requiredFields: <String>[
      'at',
      'author',
      'text',
      'is_error',
      'waiting_to_send',
    ],
  ),
];

const List<ReplyRow> _listReplyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'list_runs_command',
    commandName: 'list_runs',
    buildObjectJson: randomRunJson,
    requiredFields: <String>[
      'id',
      'task_id',
      'number',
      'status',
      'link',
      'started_by',
      'started_at',
    ],
  ),
];

void main() {
  testModelledCommandRows(_runCommandRows, _firstMemberSeed);
  testObjectReplyRows(_objectReplyRows, _firstObjectReplySeed);
  testListReplyRows(_listReplyRows, _firstListReplySeed);
  testNothingReplyProperties(
    typeName: 'cancel_run_command',
    seed: _cancelReplySeed,
    buildCommand: findCommandShape('cancel_run').buildCommand,
  );
  testNothingReplyProperties(
    typeName: 'retry_run_command',
    seed: _retryReplySeed,
    buildCommand: findCommandShape('retry_run').buildCommand,
  );
}

ModelledCommand _buildListRuns(Random random) {
  final TaskId taskId = TaskId(randomHostileText(random));
  return modelSingleFieldCommand<ListRunsCommand, TaskId>(
    wireField: 'task_id',
    wireText: taskId.value,
    givenField: taskId,
    construct: (TaskId taskId) => ListRunsCommand(taskId: taskId),
    readField: (ListRunsCommand command) => command.taskId,
  );
}

ModelledCommand _buildShowRun(Random random) {
  final RunId runId = RunId(randomHostileText(random));
  return modelSingleFieldCommand<ShowRunCommand, RunId>(
    wireField: 'run_id',
    wireText: runId.value,
    givenField: runId,
    construct: (RunId runId) => ShowRunCommand(runId: runId),
    readField: (ShowRunCommand command) => command.runId,
  );
}

ModelledCommand _buildCancelRun(Random random) {
  final RunId runId = RunId(randomHostileText(random));
  return modelSingleFieldCommand<CancelRunCommand, RunId>(
    wireField: 'run_id',
    wireText: runId.value,
    givenField: runId,
    construct: (RunId runId) => CancelRunCommand(runId: runId),
    readField: (CancelRunCommand command) => command.runId,
  );
}

ModelledCommand _buildRetryRun(Random random) {
  final RunId runId = RunId(randomHostileText(random));
  return modelSingleFieldCommand<RetryRunCommand, RunId>(
    wireField: 'run_id',
    wireText: runId.value,
    givenField: runId,
    construct: (RunId runId) => RetryRunCommand(runId: runId),
    readField: (RetryRunCommand command) => command.runId,
  );
}

ModelledCommand _buildSendChatMessage(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final RunId runId = RunId(randomHostileText(random));
  final String text = randomArgumentText(random);
  final String? forStep = random.nextBool() ? randomHostileText(random) : null;
  final SendChatMessageCommand command = SendChatMessageCommand(
    workspaceId: workspaceId,
    runId: runId,
    text: text,
    forStep: forStep,
  );
  return (
    command: command,
    givenFields: <Object?>[workspaceId, runId, text, forStep],
    keptFields: <Object?>[
      command.workspaceId,
      command.runId,
      command.text,
      command.forStep,
    ],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      'run_id': runId.value,
      'text': text,
      'for_step': forStep,
    },
  );
}
