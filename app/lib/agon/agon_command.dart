import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_task_view.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/run.dart';

typedef AgonItemWriting = Future<String> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);
typedef AgonItemRemoving = Future<void> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);
typedef AgonRunStarting = Future<Run> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);
typedef AgonChanging = Future<JsonObject?> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);

typedef AgonTaskViewReading = AgonTaskView Function(JsonObject arguments);

sealed class AgonCommand {
  const AgonCommand();
}

final class LookUpCommand extends AgonCommand {
  const LookUpCommand();
}

final class OpenItemCommand extends AgonCommand {
  const OpenItemCommand();
}

final class ShowTasksCommand extends AgonCommand {
  const ShowTasksCommand(this.readView);

  final AgonTaskViewReading readView;
}

final class DraftWorkflowCommand extends AgonCommand {
  const DraftWorkflowCommand();
}

final class WriteItemCommand extends AgonCommand {
  const WriteItemCommand(this.kind, this.write);

  final AgonItemKind kind;
  final AgonItemWriting write;
}

final class RemoveItemCommand extends AgonCommand {
  const RemoveItemCommand(this.kind, this.remove);

  final AgonItemKind kind;
  final AgonItemRemoving remove;
}

final class StartRunCommand extends AgonCommand {
  const StartRunCommand(this.start);

  final AgonRunStarting start;
}

final class ChangeCommand extends AgonCommand {
  const ChangeCommand(this.change);

  final AgonChanging change;
}

final class MessageTaskAgentCommand extends AgonCommand {
  const MessageTaskAgentCommand();
}
