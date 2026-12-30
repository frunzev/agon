import 'package:agent_orchestration/features/tasks/start_task/task_group_section.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/fakes.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';

const String _waitsForAnswer = 'waits for an answer';
const String _waitsForApproval = 'waits for an approval';
const Map<String, (TaskStatus, StepStatus?)> scenarioTaskStates =
    <String, (TaskStatus, StepStatus?)>{
      _waitsForAnswer: (TaskStatus.running, StepStatus.waitingForPerson),
      _waitsForApproval: (
        TaskStatus.waitingForApproval,
        StepStatus.waitingForApproval,
      ),
      'failed': (TaskStatus.failed, StepStatus.failed),
      'is worked on by an agent': (TaskStatus.running, StepStatus.running),
      'has not started': (TaskStatus.toDo, null),
      'is done': (TaskStatus.done, StepStatus.done),
    };

final class TasksUiWorld implements PageUiWorld {
  TasksUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester);

  @override
  final MainAgentUiWorld app;
  final List<Task> tasks = <Task>[];
  final List<Run> runs = <Run>[];
  late final LiveTasks live = LiveTasks(buildGalleryDependencies());

  WidgetTester get tester => app.tester;

  void addTask(String title, String state) {
    final (TaskStatus status, StepStatus? step) = scenarioTaskStates[state]!;
    final Task task = buildLiveTask(title: title, status: status);
    tasks.add(task);
    if (step != null) {
      runs.add(buildLiveRun(task, step));
    }
    if (state == _waitsForAnswer) {
      live.questions.ask(buildLiveQuestion(title));
    }
    if (state == _waitsForApproval) {
      live.approvals.raiseApproval(buildLiveApproval(title));
    }
  }

  Future<void> openTasks() => _openPage(const SectionRoute(AppSection.tasks));

  Future<void> openApprovals() {
    return _openPage(const SectionRoute(AppSection.approvals));
  }

  Future<void> openTask(String title) {
    final Task task = tasks.singleWhere((Task task) => task.title == title);
    return _openPage(TaskDetailRoute(task.id));
  }

  Future<void> openChat(String title) {
    return _openPage(TaskRunRoute(identifyLiveRun(title)));
  }

  Future<void> _openPage(AppRoute page) async {
    app.replaceDependencies(live.install(tasks: tasks, runs: runs));
    await app.openApp(page);
  }

  Future<void> letAgonShow(JsonObject action) async {
    app.answerWithActions(<JsonObject>[action]);
    await app.writeToAgon('show me the tasks');
    await app.letAgonFinish();
  }

  List<String> listGroupTitles(String group) {
    final Finder section = find.byWidgetPredicate(
      (Widget widget) => widget is TaskGroupSection && widget.label == group,
    );
    return <String>[
      for (final TaskRow row in tester.widgetList<TaskRow>(
        find.descendant(of: section, matching: find.byType(TaskRow)),
      ))
        row.listed.task.title,
    ];
  }

  List<String> listGroups() {
    return <String>[
      for (final TaskGroupSection section
          in tester.widgetList<TaskGroupSection>(
            find.byType(TaskGroupSection),
          ))
        section.label,
    ];
  }

  List<String> listShownTitles() {
    return <String>[
      for (final TaskRow row in tester.widgetList<TaskRow>(
        find.byType(TaskRow),
      ))
        row.listed.task.title,
    ];
  }
}
