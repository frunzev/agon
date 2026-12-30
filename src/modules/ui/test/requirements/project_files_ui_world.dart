import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_page.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/projects/browse_files/files_screen_repositories.dart';
import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/fakes/fake_file_repository.dart';
import '../support/form_finders.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/recording_native_windows.dart';
import '../support/rules/local_folder_rendering.dart';
import '../support/run_copies.dart';
import '../support/run_window_harness.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';
import 'projects_ui_world.dart';

const String _homeMark = '~';
const String _repositoryHost = 'github.com';
const String _folderBranch = 'main';
const String shownFileText = 'Written in the folder';

String nameFileOf(String folder) => 'notes of ${describeFolderName(folder)}';

final class ProjectFilesUiWorld implements PageUiWorld {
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
  final ScreenFileRepository _files = ScreenFileRepository(
    FakeFileRepository(
      sources: const <String, RepositoryFileSource>{},
      files: const <FakeRepositoryFile>[],
    ),
  );
  late LiveTasks _live;
  List<Object?> copiedTexts = const <Object?>[];

  WidgetTester get tester => projects.tester;

  @override
  MainAgentUiWorld get app => projects.app;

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
    await _addRepository(projectId, address);
    await projects.app.dependencies.projectRepository.removeRepository(
      projectId,
      describeRepositoryOf(projectName),
    );
    _folderAddresses[folder] = address;
  }

  Future<void> addRepositoryWithFile(
    String projectName, {
    required String repositoryPath,
    required String filePath,
  }) async {
    final String address = '$_repositoryHost/$repositoryPath';
    await _addRepository(
      await projects.findOrAddProject(projectName),
      address,
    );
    _holdFiles(address, <String>[filePath], branch: _folderBranch);
  }

  Future<void> _addRepository(ProjectId projectId, String address) {
    return projects.app.dependencies.projectRepository.addRepository(
      projectId,
      Repository(
        address: address,
        defaultBranch: _folderBranch,
        agentAccess: AgentAccess.pushAfterApproval,
      ),
    );
  }

  void letComputerAnswer(String folder) {
    _holdFiles(_folderAddresses[folder]!, <String>[
      nameFileOf(folder),
    ], branch: _folderBranch);
  }

  Future<void> addProjectWithFiles(
    String projectName,
    List<String> paths, {
    String branch = _folderBranch,
  }) async {
    await projects.findOrAddProject(projectName);
    _holdFiles(describeRepositoryOf(projectName), paths, branch: branch);
  }

  Future<void> bringRunnerOnline(String projectName, String filePath) async {
    await addProjectWithFiles(projectName, <String>[filePath]);
    _answerFiles(await projects.findOrAddProject(projectName));
  }

  void holdAnswers() {
    _files.heldOperations.addAll(FileOperation.values);
  }

  Future<void> deleteFolder(String folder, String projectName) async {
    final String address = describeRepositoryOf(projectName);
    _heldFiles.removeWhere(
      (FakeRepositoryFile file) =>
          file.repositoryAddress == address &&
          file.path.startsWith('$folder/'),
    );
    _answerFiles(await projects.findOrAddProject(projectName));
  }

  void _holdFiles(
    String repositoryAddress,
    List<String> paths, {
    required String branch,
  }) {
    final Device computer = projects.app.dependencies.deviceRepository
        .currentDevice();
    _heldSources[repositoryAddress] = FilesFromRunner(
      runnerId: computer.id,
      runnerName: computer.name,
      branches: <String>{
        ...?_heldSources[repositoryAddress]?.branches,
        branch,
      }.toList(),
      taskBranches: const <String>[],
    );
    for (final String path in paths) {
      _heldFiles.add(
        FakeRepositoryFile(
          repositoryAddress: repositoryAddress,
          path: path,
          size: shownFileText.length,
          preview: const TextFilePreview(shownFileText),
          branch: branch,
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
    await tapVisible(tester, find.byTooltip('Browse files').first);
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
    _answerFiles(projectId);
    projects.app.replaceDependencies(
      replaceRepositories(projects.app.dependencies, fileRepository: _files),
    );
  }

  void _answerFiles(ProjectId projectId) {
    final Project project = projects.app.dependencies.projectRepository
        .findProject(projectId);
    _files.answers = FakeFileRepository(
      sources: <String, RepositoryFileSource>{
        for (final Repository repository in project.repositories)
          repository.address: FilesWithoutRunner(holders: _offlineHolders),
        ..._heldSources,
      },
      files: _heldFiles,
    );
  }

  void _installTasks() {
    _live = LiveTasks(projects.app.dependencies);
    projects.app.replaceDependencies(
      _live.install(tasks: _tasks, runs: _runs),
    );
  }
}
