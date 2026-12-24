import 'package:agent_orchestration/data/fakes/fake_file_repository.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/tasks/task_page.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/run_copies.dart';
import 'live_task_world.dart';
import 'projects_ui_world.dart';

final class ProjectFilesUiWorld {
  ProjectFilesUiWorld({required WidgetTester tester})
    : projects = ProjectsUiWorld(tester: tester);

  final ProjectsUiWorld projects;
  final List<RepositoryHolder> _offlineHolders = <RepositoryHolder>[];
  final List<Task> _tasks = <Task>[];
  final List<Run> _runs = <Run>[];

  WidgetTester get tester => projects.tester;

  AppRoute get shownRoute => projects.app.navigation.currentRoute;

  void addOfflineHolder(String runnerName, DateTime lastSeen) {
    _offlineHolders.add(
      RepositoryHolder(name: runnerName, lastSeen: lastSeen),
    );
  }

  List<String> get offlineHolderNames {
    return <String>[
      for (final RepositoryHolder holder in _offlineHolders) holder.name,
    ];
  }

  List<String> get taskTitles {
    return <String>[for (final Task task in _tasks) task.title];
  }

  Future<Task> addTask(String title, String projectName) async {
    final Task task = buildLiveTask(
      title: title,
      status: TaskStatus.running,
      projectId: await projects.findOrAddProject(projectName),
    );
    _tasks.add(task);
    return task;
  }

  void addRunOnBranch(Task task, String branch) {
    final Run run = buildLiveRun(task, StepStatus.running);
    _runs.add(copyRunOnBranch(run, branch));
  }

  Future<void> openFiles(String projectName) async {
    final ProjectId projectId = await projects.findOrAddProject(projectName);
    _installFiles(projectName);
    await projects.app.openApp(ProjectRoute(projectId));
    await tapVisible(tester, find.byTooltip('Browse files'));
    await pumpFrames(tester);
  }

  Future<void> openTask(String title) async {
    _installTasks();
    final Task task = _tasks.singleWhere((Task task) => task.title == title);
    await projects.app.openApp(
      findTaskPage(
        task: task,
        taskRepository: projects.app.dependencies.taskRepository,
      ),
    );
  }

  void _installFiles(String projectName) {
    projects.app.replaceDependencies(
      replaceRepositories(
        projects.app.dependencies,
        fileRepository: FakeFileRepository(
          sources: <String, RepositoryFileSource>{
            describeRepositoryOf(projectName): FilesWithoutRunner(
              holders: _offlineHolders,
            ),
          },
          files: const <FakeRepositoryFile>[],
        ),
      ),
    );
  }

  void _installTasks() {
    final LiveTasks live = LiveTasks(projects.app.dependencies);
    projects.app.replaceDependencies(live.install(tasks: _tasks, runs: _runs));
  }
}
