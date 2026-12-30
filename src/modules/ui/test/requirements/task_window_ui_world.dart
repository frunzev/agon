import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/agent_conversation.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/tasks/run_task/support/run_page_header_pages.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/recording_native_windows.dart';
import '../support/rules/agent_kind_label.dart';
import '../support/run_copies.dart';
import '../support/screens/planned_refusal.dart';
import '../support/screens/refusing_work_repositories.dart';
import '../support/watched_terminals.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';
import 'workflows_ui_dependencies.dart';
import 'workflows_ui_screens.dart';

const String _callId = 'latest-call';

final class TaskWindowUiWorld implements PageUiWorld {
  TaskWindowUiWorld({required this.tester});

  final WidgetTester tester;
  final RecordingRunWindowOpener windowOpener = RecordingRunWindowOpener();
  final LiveTasks live = LiveTasks(buildGalleryDependencies());
  final List<LogLine> log = <LogLine>[];
  final List<ChatMessage> chat = <ChatMessage>[];
  final Map<String, int> lineCountByPath = <String, int>{};
  late final MainAgentUiWorld mainAgent = MainAgentUiWorld(tester: tester);
  final RecordingOnTopSwitch onTopSwitch = RecordingOnTopSwitch();
  final PlannedRefusal messageRefusal = PlannedRefusal();
  final PlannedRefusal fileRefusal = PlannedRefusal();
  AgentKind agent = AgentKind.claudeCode;
  List<String> slashCommands = const <String>[];
  ({String title, String text})? askedQuestion;
  List<Object?> copiedTexts = const <Object?>[];
  AppDependencies? workflowDependencies;
  StepStatus stepStatus = StepStatus.running;
  late AppDependencies dependencies;
  late AppNavigation navigation;
  late String openedTitle;
  bool isTaskOpen = false;

  @override
  MainAgentUiWorld get app => mainAgent;

  Run get openedRun {
    final Task task = dependencies.taskRepository.listTasks().singleWhere(
      (Task listed) => listed.title == openedTitle,
    );
    return dependencies.taskRepository.findRun(
      dependencies.taskRepository.listRuns(task.id).single.id,
    );
  }

  Future<void> openTask(String title) async {
    openedTitle = title;
    isTaskOpen = true;
    final AppDependencies installed =
        workflowDependencies ?? _installTask(title);
    dependencies = replaceRepositories(
      installed,
      terminalRepository: WatchedTerminals(installed.terminalRepository),
      chatRepository: RefusingChatRepository(
        stored: installed.chatRepository,
        refusal: messageRefusal,
        fileRefusal: fileRefusal,
      ),
    );
    navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: TaskRunRoute(openedRun.id),
      dependencies: dependencies,
      runWindowOpener: windowOpener,
    );
  }

  AppDependencies _installTask(String title) {
    final Task task = buildLiveTask(
      title: title,
      status: TaskStatus.running,
      agent: agent,
    );
    final Run loggedRun = copyRunWithLog(buildLiveRun(task, stepStatus), log);
    final Run run = listSlashCommands(
      run: copyRunWithChat(loggedRun, chat),
      stepName: labelAgentKind(agent),
      commands: slashCommands,
    );
    return live.install(tasks: <Task>[task], runs: <Run>[run]);
  }

  void addLine(String text, ToolActivity? toolActivity) {
    log.add(
      LogLine(
        at: galleryNow,
        stepName: labelAgentKind(AgentKind.claudeCode),
        text: text,
        isError: false,
        toolActivity: toolActivity,
      ),
    );
  }

  void addCall(
    String text, {
    String input = '',
    List<FileChange> fileChanges = const <FileChange>[],
  }) {
    addLine(
      text,
      ToolCall(
        callId: _callId,
        toolName: text,
        input: input,
        fileChanges: fileChanges,
      ),
    );
  }

  void addOutput(String text) {
    addLine('', ToolOutput(callId: _callId, text: text));
  }

  void addFileDiff(FileDiff diff) {
    final String callId = 'file-change-${log.length}';
    addLine(
      'Edited ${diff.path}',
      ToolCall(
        callId: callId,
        toolName: 'Edit',
        input: diff.path,
        fileChanges: const <FileChange>[],
      ),
    );
    addLine(
      '',
      ToolOutput(callId: callId, text: '', fileDiffs: <FileDiff>[diff]),
    );
  }

  void showLatestLog() {
    live.taskRepository.showRun(copyRunWithLog(openedRun, log));
  }
}

Finder findAnnounced(String announcement) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is Semantics && widget.properties.label == announcement,
  );
}

void installRunningWorkflow(
  TaskWindowUiWorld world, {
  required String title,
  required List<PlacedAgent> agents,
}) {
  final Workflow workflow = buildScenarioWorkflow(
    workflowName: convertLabelToName(title),
    agents: <ScenarioAgent>[
      for (final PlacedAgent agent in agents) placeOnItsRunner(agent),
    ],
  );
  world.workflowDependencies = buildRunningWorkflowDependencies(
    taskTitle: title,
    workflow: workflow,
    agents: agents,
  );
}
