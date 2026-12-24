import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/agent_kind_label.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../screens/task_run/support/run_page_header_pages.dart';
import '../support/app_harness.dart';
import '../support/run_copies.dart';
import 'live_task_world.dart';
import 'workflows_ui_dependencies.dart';
import 'workflows_ui_screens.dart';

const String _callId = 'latest-call';

final class TaskWindowUiWorld {
  TaskWindowUiWorld({required this.tester});

  final WidgetTester tester;
  final RecordingRunWindowOpener windowOpener = RecordingRunWindowOpener();
  final LiveTasks live = LiveTasks(buildGalleryDependencies());
  final List<LogLine> log = <LogLine>[];
  final Map<String, int> lineCountByPath = <String, int>{};
  AppDependencies? workflowDependencies;
  StepStatus stepStatus = StepStatus.running;
  late AppDependencies dependencies;
  late AppNavigation navigation;
  late String openedTitle;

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
    dependencies = workflowDependencies ?? _installTask(title);
    navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: TaskRunRoute(openedRun.id),
      dependencies: dependencies,
      runWindowOpener: windowOpener,
    );
  }

  AppDependencies _installTask(String title) {
    final Task task = buildLiveTask(title: title, status: TaskStatus.running);
    return live.install(
      tasks: <Task>[task],
      runs: <Run>[copyRunWithLog(buildLiveRun(task, stepStatus), log)],
    );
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
