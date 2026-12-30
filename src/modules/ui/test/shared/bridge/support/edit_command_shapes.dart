import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/live_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'model_reply_encoders.dart';
import 'node_json_primitives.dart';
import 'random_catalog_json.dart';
import 'random_live_json.dart';
import 'random_typed_values.dart';
import 'random_work_json.dart';

const Set<String> _runOnlyFields = <String>{'run_id'};

const List<CommandShape> editCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'update_task',
    argumentFields: <String>{'task_id', 'task'},
    buildCommand: _buildUpdateTask,
    buildReplyJson: randomTaskJson,
    encodeReply: encodeTaskReply,
  ),
  CommandShape(
    commandName: 'update_job',
    argumentFields: <String>{'task_id', 'task', 'schedule'},
    buildCommand: _buildUpdateJob,
    buildReplyJson: randomTaskJson,
    encodeReply: encodeTaskReply,
  ),
  CommandShape(
    commandName: 'update_project',
    argumentFields: <String>{'project_id', 'name', 'approval_policy'},
    buildCommand: _buildUpdateProject,
    buildReplyJson: randomProjectJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'remove_repository',
    argumentFields: <String>{'project_id', 'address'},
    buildCommand: _buildRemoveRepository,
    buildReplyJson: _randomRepositoriesJson,
    encodeReply: encodeListReply,
  ),
  CommandShape(
    commandName: 'watch_run',
    argumentFields: _runOnlyFields,
    buildCommand: _buildWatchRun,
    buildReplyJson: randomWatchViewJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'stop_watching_run',
    argumentFields: _runOnlyFields,
    buildCommand: _buildStopWatchingRun,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'update_repository',
    argumentFields: <String>{'project_id', 'repository'},
    buildCommand: _buildUpdateRepository,
    buildReplyJson: randomProjectJson,
    encodeReply: encodeValueReply,
  ),
];

NodeCommand<Object?> _buildUpdateTask(Random random) {
  return UpdateTaskCommand(
    taskId: randomTaskId(random),
    task: randomTaskArguments(random),
  );
}

NodeCommand<Object?> _buildUpdateJob(Random random) {
  return UpdateJobCommand(
    taskId: randomTaskId(random),
    task: randomTaskArguments(random),
    schedule: decodeSchedule(randomScheduleJson(random)),
  );
}

NodeCommand<Object?> _buildUpdateProject(Random random) {
  return UpdateProjectCommand(
    projectId: randomProjectId(random),
    projectName: randomText(random),
    approvalPolicy: randomOptionalApprovalPolicy(random),
  );
}

NodeCommand<Object?> _buildUpdateRepository(Random random) {
  return UpdateRepositoryCommand(
    projectId: randomProjectId(random),
    repository: Repository.fromJson(randomRepositoryJson(random)),
  );
}

NodeCommand<Object?> _buildRemoveRepository(Random random) {
  return RemoveRepositoryCommand(
    projectId: randomProjectId(random),
    address: randomText(random),
  );
}

NodeCommand<Object?> _buildWatchRun(Random random) {
  return WatchRunCommand(runId: randomRunId(random));
}

NodeCommand<Object?> _buildStopWatchingRun(Random random) {
  return StopWatchingRunCommand(runId: randomRunId(random));
}

List<Object?> _randomRepositoriesJson(Random random) {
  return randomListOf(random, randomRepositoryJson);
}
