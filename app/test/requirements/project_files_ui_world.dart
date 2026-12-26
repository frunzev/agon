import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/data/rules/run_files.dart';
import 'package:agent_orchestration/screens/tasks/task_page.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/rules/local_folder_rendering.dart';
import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/fakes/fake_file_repository.dart';
import '../support/form_finders.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/recording_native_windows.dart';
import '../support/run_copies.dart';
import '../support/run_window_harness.dart';
import 'live_task_world.dart';
import 'projects_ui_world.dart';

const String _homeMark = '~';
const String _folderBranch = 'main';
const String shownFileText = 'Written in the folder';

String nameFileOf(String folder) => 'notes of ${describeFolderName(folder)}';

final class ProjectFilesUiWorld {
  ProjectFilesUiWorld({required WidgetTester tester})
    : projects = ProjectsUiWorld(tester: tester);

  final ProjectsUiWorld projects;
  final List<RepositoryHolder> _offlineHolders = <RepositoryHolder>[];
  final List<Task> _tasks = <Task>[];
  final List<Run> _runs = <Run>[];
  final Map<String, String> _folderAddresses = <String, String>{};
  final Map<String, FilesFromRunner> _heldSources =
      <String, FilesFromRunner>{};
  final List<FakeRepositoryFile> _heldFiles = <FakeRepositoryFile>[];
  late LiveTasks _live;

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

  Future<void> addFolderProject({
    required String projectName,
    required String folder,
    required DeviceId computerId,
  }) async {
    final ProjectId projectId = await projects.findOrAddProject(projectName);
    final String address = renderLocalFolderAddress(
      deviceId: computerId,
      path: folder.replaceFirst(_homeMark, ''),
    );
    final ProjectRepository repository =
        projects.app.dependencies.projectRepository;
    await repository.addRepository(
      projectId,
      Repository(
        address: address,
        defaultBranch: _folderBranch,
        agentAccess: AgentAccess.pushAfterApproval,
      ),
    );
    await repository.removeRepository(
      projectId,
      describeRepositoryOf(projectName),
    );
    _folderAddresses[folder] = address;
  }

  void letComputerAnswer(String folder) {
    _holdFiles(_folderAddresses[folder]!, <String>[nameFileOf(folder)]);
  }

  Future<void> addProjectWithFiles(
    String projectName,
    List<String> paths,
  ) async {
    await projects.findOrAddProject(projectName);
    _holdFiles(describeRepositoryOf(projectName), paths);
  }

  void _holdFiles(String repositoryAddress, List<String> paths) {
    final Device computer = projects.app.dependencies.deviceRepository
        .currentDevice();
    _heldSources[repositoryAddress] = FilesFromRunner(
      runnerId: computer.id,
      runnerName: computer.name,
      branches: const <String>[_folderBranch],
      taskBranches: const <String>[],
    );
    for (final String path in paths) {
      _heldFiles.add(
        FakeRepositoryFile(
          repositoryAddress: repositoryAddress,
          path: path,
          size: shownFileText.length,
          preview: const TextFilePreview(shownFileText),
        ),
      );
    }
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
    _installFiles(projectId);
    await projects.app.openApp(ProjectRoute(projectId));
    await tapVisible(tester, find.byTooltip('Browse files'));
    await pumpFrames(tester);
  }

  Task _findTask(String title) {
    return _tasks.singleWhere((Task task) => task.title == title);
  }

  Future<void> openTaskInOwnWindow(String title) async {
    _installFiles(_findTask(title).projectId);
    _installTasks();
    await pumpRunWindow(
      tester,
      runId: identifyLiveRun(title),
      dependencies: projects.app.dependencies,
      onTopSwitch: RecordingOnTopSwitch(),
    );
  }

  Future<void> letAgentOpenFile(String title, String taskPath) async {
    final Run run = _live.taskRepository.findRun(identifyLiveRun(title));
    final LogLine opening = LogLine(
      at: galleryNow,
      stepName: run.steps.single.name,
      text: 'Opened $taskPath',
      isError: false,
      toolActivity: ToolCall(
        callId: 'open-file',
        toolName: openFileToolName,
        input: taskPath,
        fileChanges: const <FileChange>[],
      ),
    );
    _live.taskRepository.showRun(
      copyRunWithLog(run, <LogLine>[...run.log, opening]),
    );
    await pumpFrames(tester);
  }

  Future<void> openTask(String title) async {
    final Task task = _findTask(title);
    _installFiles(task.projectId);
    _installTasks();
    await projects.app.openApp(
      findTaskPage(
        task: task,
        taskRepository: projects.app.dependencies.taskRepository,
      ),
    );
  }

  void _installFiles(ProjectId projectId) {
    final String shownAddress = projects.app.dependencies.projectRepository
        .findProject(projectId)
        .repositories
        .single
        .address;
    projects.app.replaceDependencies(
      replaceRepositories(
        projects.app.dependencies,
        fileRepository: FakeFileRepository(
          sources: <String, RepositoryFileSource>{
            shownAddress: FilesWithoutRunner(holders: _offlineHolders),
            ..._heldSources,
          },
          files: _heldFiles,
        ),
      ),
    );
  }

  void _installTasks() {
    _live = LiveTasks(projects.app.dependencies);
    projects.app.replaceDependencies(
      _live.install(tasks: _tasks, runs: _runs),
    );
  }
}
