import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_computer_use.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_local_times.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_reading.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_workspace_opening.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/sandboxed_agon.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/agon_messages.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';

const String _textField = 'text';
const String _runIdField = 'run_id';
const String _onlyLookingProblem =
    'Only the user can ask for this, not the answer of an agent';

enum AgonPermission { everything, onlyLooking }

typedef TaskAgentAsked = void Function(
  Task task,
  RunId runId,
  int earlierAnswerCount,
);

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

  AgonWorkspaceOpening get _workspaceOpening =>
      AgonWorkspaceOpening(dependencies: dependencies, navigation: navigation);

  Future<AgonResult> carryOut(
    AgonAction action,
    AgonPermission permission,
  ) async {
    final AgonCommand? command = agonCommands[action.name];
    if (command == null) {
      return _refuse(action, 'There is no command ${action.name}');
    }
    if (permission == AgonPermission.onlyLooking && !command.onlyLooks) {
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

  Future<AgonResult> _carryOut(AgonAction action, AgonCommand command) async {
    final bool isKeptAway = !isSandboxOff(
      dependencies.runnerRepository.findThisDeviceOffers(),
    );
    if (isKeptAway && reachesComputer(command, action.arguments)) {
      throw DesktopRefusal(sandboxOnProblem);
    }

    switch (command) {
      case LookUpCommand():
        final Object? reply = await dependencies.agonRepository.lookUp(action);
        final Object? localReply = showTimesInLocalTime(
          isKeptAway ? hideComputerFacts(reply) : reply,
          utcOffset: dependencies.clock.now().timeZoneOffset,
        );
        return _report(action, reply: localReply);
      case OpenItemCommand():
        return _openItem(action);
      case OpenSectionCommand():
        navigation.openSection(
          SectionRoute(
            readField(action.arguments, 'section', AppSection.decode),
          ),
        );
        return _report(action);
      case OpenWorkspaceCommand():
        await _workspaceOpening.openNamedBy(action);
        return _report(action);
      case ShowTasksCommand():
        final AgonTaskView view = command.readView(action.arguments);
        navigation.openSection(const SectionRoute(AppSection.tasks));
        await stage.showTasks(view);
        return _report(action);
      case DraftWorkflowCommand():
        await _playOnWorkPage(action, AgonItemKind.workflow);
        return _report(action);
      case WriteItemCommand():
        return await _writeItem(action, command);
      case RemoveItemCommand():
        navigation.openSection(SectionRoute(command.kind.section));
        await command.remove(dependencies, action.arguments);
        return _report(action);
      case ChangeRunCommand():
        return await _changeRun(action, command);
      case ChangeCommand():
        navigation.openSection(SectionRoute(command.section));
        final JsonObject? reply = await command.change(
          dependencies,
          action.arguments,
        );
        return _report(action, reply: reply);
      case MessageTaskAgentCommand():
        return await _writeToTaskAgent(action);
      case LookAtScreenCommand():
        return await _lookAtScreen(action);
      case UseComputerCommand():
        final DesktopStep step = command.readStep(action.arguments);
        await _openComputerUse().carryOut(step);
        return _report(action);
    }
  }

  Future<AgonResult> _lookAtScreen(AgonAction action) async {
    return AgonResult(
      command: action.name,
      item: null,
      reply: null,
      problem: null,
      picture: await _openComputerUse().lookAtScreen(),
    );
  }

  AgonComputerUse _openComputerUse() {
    final DesktopGate? gate = dependencies.desktopGate;
    if (gate == null) {
      throw DesktopRefusal(noComputerProblem);
    }
    return AgonComputerUse(
      gate: gate,
      agonRepository: dependencies.agonRepository,
      stage: stage,
    );
  }

  AgonResult _report(AgonAction action, {AgonItem? item, Object? reply}) {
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
    return _report(action, item: item);
  }

  Future<AgonResult> _writeItem(
    AgonAction action,
    WriteItemCommand command,
  ) async {
    await _workspaceOpening.openForWorkOf(action);
    if (action.name == saveWorkflowCommand) {
      stage.open(readSavedWorkflow(action, dependencies));
    }

    try {
      final AgonWork work = await _playOnWorkPage(action, command.kind);
      await _workspaceOpening.openForWorkOf(action);
      final AgonItem item = AgonItem(
        kind: command.kind,
        id: await command.write(dependencies, action.arguments),
        title: work.name!,
      );
      final bool isWorkShown = navigation.currentRoute is AgonWorkRoute;
      if (isWorkShown && !isAgonItemMissing(item, dependencies)) {
        _openPage(item);
      }
      return _report(action, item: item);
    } finally {
      _leaveWorkPage();
      stage.clear();
    }
  }

  Future<AgonWork> _playOnWorkPage(
    AgonAction action,
    AgonItemKind kind,
  ) async {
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
    return work;
  }

  Future<AgonResult> _writeToTaskAgent(AgonAction action) async {
    final RunId runId = RunId(
      readField(action.arguments, _runIdField, decodeText),
    );
    final String text = readField(action.arguments, _textField, decodeText);
    await _workspaceOpening.openForWorkOf(action);
    final Run run = await dependencies.taskRepository.refreshRun(runId);
    final Task task = dependencies.taskRepository.findTask(run.taskId);
    final int earlierAnswerCount = readTaskChat(run).answers.length;
    navigation.openRoute(TaskRunRoute(runId));
    try {
      await stage.typeTaskMessage(text);
    } finally {
      stage.finishTaskMessage();
    }

    await _workspaceOpening.openForWorkOf(action);
    await dependencies.chatRepository.sendMessage(
      runId,
      signAsAgon(text),
      choice: readChoiceField(action.arguments),
    );
    onTaskAgentAsked(task, runId, earlierAnswerCount);
    return _report(action);
  }

  Future<AgonResult> _changeRun(
    AgonAction action,
    ChangeRunCommand command,
  ) async {
    final Run run = await command.change(dependencies, action.arguments);
    navigation.openRoute(TaskRunRoute(run.id));
    return _report(
      action,
      reply: <String, Object?>{_runIdField: run.id.value},
    );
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
