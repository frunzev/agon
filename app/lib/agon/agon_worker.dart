import 'package:agent_orchestration/agon/agon_command.dart';
import 'package:agent_orchestration/agon/agon_command_list.dart';
import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/agon/agon_local_times.dart';
import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/agon/agon_stage.dart';
import 'package:agent_orchestration/agon/agon_task_view.dart';
import 'package:agent_orchestration/agon/agon_work.dart';
import 'package:agent_orchestration/agon/agon_work_reading.dart';
import 'package:agent_orchestration/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/agon_messages.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

const String _textField = 'text';
const String _runIdField = 'run_id';
const String _onlyLookingProblem =
    'Only the user can ask for this, not the answer of an agent';

enum AgonPermission { everything, onlyLooking }

typedef TaskAgentAsked = void Function(RunId runId, int earlierAnswerCount);

final class AgonWorker {
  const AgonWorker({
    required this.dependencies,
    required this.navigation,
    required this.stage,
    required this.onTaskAgentAsked,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final AgonStage stage;
  final TaskAgentAsked onTaskAgentAsked;

  Future<AgonResult> carryOut(
    AgonAction action,
    AgonPermission permission,
  ) async {
    final AgonCommand? command = agonCommands[action.name];
    if (command == null) {
      return _refuse(action, 'There is no command ${action.name}');
    }
    if (permission == AgonPermission.onlyLooking && !_onlyLooks(command)) {
      return _refuse(action, _onlyLookingProblem);
    }

    try {
      return await _carryOut(action, command);
    } on FormatException catch (problem) {
      return _refuse(action, problem.message);
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      return _refuse(action, explanation);
    }
  }

  AgonResult _refuse(AgonAction action, String problem) {
    return AgonResult(
      command: action.name,
      item: null,
      reply: null,
      problem: problem,
    );
  }

  bool _onlyLooks(AgonCommand command) {
    return switch (command) {
      LookUpCommand() ||
      OpenItemCommand() ||
      ShowTasksCommand() ||
      DraftWorkflowCommand() => true,
      WriteItemCommand() ||
      RemoveItemCommand() ||
      StartRunCommand() ||
      ChangeCommand() ||
      MessageTaskAgentCommand() => false,
    };
  }

  Future<AgonResult> _carryOut(AgonAction action, AgonCommand command) async {
    switch (command) {
      case LookUpCommand():
        final Object? reply = await dependencies.agonRepository.lookUp(action);
        final Object? localReply = showTimesInLocalTime(
          reply,
          utcOffset: dependencies.clock.now().timeZoneOffset,
        );
        return _report(action, null, localReply);
      case OpenItemCommand():
        return _openItem(action);
      case ShowTasksCommand():
        final AgonTaskView view = command.readView(action.arguments);
        navigation.openSection(const SectionRoute(AppSection.tasks));
        await stage.showTasks(view);
        return _report(action, null, null);
      case DraftWorkflowCommand():
        await _playOnWorkPage(action, AgonItemKind.workflow);
        return _report(action, null, null);
      case WriteItemCommand():
        return await _writeItem(action, command);
      case RemoveItemCommand():
        navigation.openSection(SectionRoute(command.kind.section));
        await command.remove(dependencies, action.arguments);
        return _report(action, null, null);
      case StartRunCommand():
        return await _startRun(action, command);
      case ChangeCommand():
        final JsonObject? reply = await command.change(
          dependencies,
          action.arguments,
        );
        return _report(action, null, reply);
      case MessageTaskAgentCommand():
        return await _writeToTaskAgent(action);
    }
  }

  AgonResult _report(AgonAction action, AgonItem? item, Object? reply) {
    return AgonResult(
      command: action.name,
      item: item,
      reply: reply,
      problem: null,
    );
  }

  AgonResult _openItem(AgonAction action) {
    final AgonItem item = findAgonItem(
      kind: readField(action.arguments, 'kind', AgonItemKind.decode),
      id: readField(action.arguments, 'id', decodeText),
      dependencies: dependencies,
    );
    _openPage(item);
    return _report(action, item, null);
  }

  Future<AgonResult> _writeItem(
    AgonAction action,
    WriteItemCommand command,
  ) async {
    final AgonItemKind kind = command.kind;
    if (action.name == saveWorkflowCommand) {
      stage.open(describeSavedWorkflow(_findSavedWorkflow(action)));
    }

    try {
      await _playOnWorkPage(action, kind);
      final AgonItem item = findAgonItem(
        kind: kind,
        id: await command.write(dependencies, action.arguments),
        dependencies: dependencies,
      );
      if (navigation.currentRoute is AgonWorkRoute) {
        _openPage(item);
      }
      return _report(action, item, null);
    } finally {
      _leaveWorkPage();
      stage.clear();
    }
  }

  Future<void> _playOnWorkPage(AgonAction action, AgonItemKind kind) async {
    final AgonWork work = readAgonWork(
      action: action,
      kind: kind,
      dependencies: dependencies,
    );
    final AgonWorkRoute workPage = AgonWorkRoute(kind.section);
    if (navigation.currentRoute != workPage) {
      navigation.openSection(SectionRoute(kind.section));
      navigation.openRoute(workPage);
    }
    await stage.play(work);
  }

  Workflow _findSavedWorkflow(AgonAction action) {
    final JsonObject workflow = readField(
      action.arguments,
      AgonItemKind.workflow.wireName,
      decodeObject,
    );
    return dependencies.workflowRepository.findWorkflow(
      WorkflowId(readField(workflow, 'id', decodeText)),
    );
  }

  Future<AgonResult> _writeToTaskAgent(AgonAction action) async {
    final RunId runId = RunId(
      readField(action.arguments, _runIdField, decodeText),
    );
    final String text = readField(action.arguments, _textField, decodeText);
    final Run run = await dependencies.taskRepository.refreshRun(runId);
    final int earlierAnswerCount = readTaskChat(run).answers.length;
    navigation.openRoute(TaskRunRoute(runId));
    try {
      await stage.typeTaskMessage(text);
    } finally {
      stage.finishTaskMessage();
    }

    await dependencies.chatRepository.sendMessage(
      runId,
      signAsAgon(text),
      choice: readChoiceField(action.arguments),
    );
    onTaskAgentAsked(runId, earlierAnswerCount);
    return _report(action, null, null);
  }

  Future<AgonResult> _startRun(
    AgonAction action,
    StartRunCommand command,
  ) async {
    final Run run = await command.start(dependencies, action.arguments);
    navigation.openRoute(TaskRunRoute(run.id));
    return _report(action, null, <String, Object?>{_runIdField: run.id.value});
  }

  void _openPage(AgonItem item) {
    openAgonItem(
      item: item,
      dependencies: dependencies,
      navigation: navigation,
    );
  }

  void _leaveWorkPage() {
    if (navigation.currentRoute is AgonWorkRoute) {
      navigation.closeRoute();
    }
  }
}
