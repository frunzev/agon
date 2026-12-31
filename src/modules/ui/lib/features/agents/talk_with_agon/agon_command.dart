import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

typedef AgonItemWriting = Future<String> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);
typedef AgonItemRemoving = Future<void> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);
typedef AgonRunChanging = Future<Run> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);
typedef AgonChanging = Future<JsonObject?> Function(
  AppDependencies dependencies,
  JsonObject arguments,
);

typedef AgonTaskViewReading = AgonTaskView Function(JsonObject arguments);
typedef DesktopStepReading = DesktopStep Function(JsonObject arguments);

sealed class AgonCommand {
  const AgonCommand();

  bool get onlyLooks {
    return switch (this) {
      LookUpCommand() ||
      OpenItemCommand() ||
      OpenSectionCommand() ||
      ShowTasksCommand() ||
      DraftWorkflowCommand() => true,
      OpenWorkspaceCommand() ||
      WriteItemCommand() ||
      RemoveItemCommand() ||
      ChangeRunCommand() ||
      ChangeCommand() ||
      MessageTaskAgentCommand() ||
      LookAtScreenCommand() ||
      UseComputerCommand() => false,
    };
  }
}

final class LookUpCommand extends AgonCommand {
  const LookUpCommand();
}

final class OpenItemCommand extends AgonCommand {
  const OpenItemCommand();
}

final class OpenSectionCommand extends AgonCommand {
  const OpenSectionCommand();
}

final class OpenWorkspaceCommand extends AgonCommand {
  const OpenWorkspaceCommand();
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

final class ChangeRunCommand extends AgonCommand {
  const ChangeRunCommand(this.change);

  final AgonRunChanging change;
}

final class ChangeCommand extends AgonCommand {
  const ChangeCommand(this.section, this.change) : touchesComputer = false;

  const ChangeCommand.onComputer(this.section, this.change)
    : touchesComputer = true;

  final AppSection section;
  final AgonChanging change;
  final bool touchesComputer;
}

final class MessageTaskAgentCommand extends AgonCommand {
  const MessageTaskAgentCommand();
}

final class LookAtScreenCommand extends AgonCommand {
  const LookAtScreenCommand();
}

final class UseComputerCommand extends AgonCommand {
  const UseComputerCommand(this.readStep);

  final DesktopStepReading readStep;
}
