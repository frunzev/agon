import 'package:agent_orchestration/shared/bridge/codecs/task_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/run_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

Future<List<Task>> fetchCurrentWorkspaceTasks({
  required NodeCommandChannel channel,
  required WorkspaceRepository workspaceRepository,
}) async {
  final WorkspaceId? workspaceId = findCurrentWorkspaceId(workspaceRepository);
  if (workspaceId == null) {
    return const <Task>[];
  }

  final node.TasksView view = await executeNodeCommand(
    channel,
    ListTasksCommand(workspaceId: workspaceId),
  );
  final List<Task> tasks = <Task>[
    for (final node.TaskView taskView in view.tasks) taskView.task,
  ];
  return List<Task>.unmodifiable(tasks);
}

Future<List<node.JobView>> fetchCurrentWorkspaceJobViews({
  required NodeCommandChannel channel,
  required WorkspaceRepository workspaceRepository,
}) async {
  final WorkspaceId? workspaceId = findCurrentWorkspaceId(workspaceRepository);
  if (workspaceId == null) {
    return const <node.JobView>[];
  }

  return await executeNodeCommand(
    channel,
    ListJobsCommand(workspaceId: workspaceId),
  );
}

Future<List<Run>> fetchTaskRuns({
  required NodeCommandChannel channel,
  required TaskId taskId,
}) async {
  return await executeNodeCommand(channel, ListRunsCommand(taskId: taskId));
}
