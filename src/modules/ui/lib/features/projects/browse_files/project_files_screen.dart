import 'dart:async';

import 'package:agent_orchestration/features/projects/browse_files/branch_choice.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_pickers.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_controller.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/features/projects/browse_files/no_runner_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/readme_column.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:flutter/material.dart';

const String _rootFolder = '';
const String _taskLabel = 'Task';
const SectionRoute _devicesRoute = SectionRoute(AppSection.devices);

class ProjectFilesScreen extends StatefulWidget {
  const ProjectFilesScreen({
    required this.route,
    required this.projectRepository,
    required this.fileRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final ProjectFilesRoute route;
  final ProjectRepository projectRepository;
  final FileRepository fileRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  State<ProjectFilesScreen> createState() => _ProjectFilesScreenState();
}

class _ProjectFilesScreenState extends State<ProjectFilesScreen> {
  RepositoryFileSource? _source;
  String? _branch;
  FileTreeController? _tree;
  String? _problem;

  @override
  void initState() {
    super.initState();
    unawaited(_openRepository());
  }

  @override
  void dispose() {
    _tree?.dispose();
    super.dispose();
  }

  Future<void> _openRepository() async {
    final ProjectFilesRoute route = widget.route;
    final RepositoryFileSource? source = await _attempt(
      () => widget.fileRepository.openRepository(
        projectId: route.projectId,
        repositoryAddress: route.repositoryAddress,
        preferredRunnerId: route.preferredRunnerId,
      ),
    );
    if (!mounted || source == null) {
      return;
    }
    if (source is! FilesFromRunner) {
      setState(() => _source = source);
      return;
    }

    final String? branch = chooseInitialBranch(
      source: source,
      requestedBranch: route.branch,
      defaultBranch: _findRepository().defaultBranch,
    );
    final FileTreeController? tree = branch == null
        ? null
        : FileTreeController(
            fileRepository: widget.fileRepository,
            location: _locate(source, branch),
          );
    setState(() {
      _source = source;
      _branch = branch;
      _tree = tree;
    });
    if (tree == null) {
      return;
    }
    await tree.revealFolders(const <String>[_rootFolder]);
  }

  Future<Answer?> _attempt<Answer>(Future<Answer> Function() question) async {
    try {
      return await question();
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      if (mounted) {
        setState(() => _problem = explanation);
      }
      return null;
    }
  }

  void _tryAgain() {
    _tree?.dispose();
    setState(() {
      _source = null;
      _branch = null;
      _tree = null;
      _problem = null;
    });
    unawaited(_openRepository());
  }

  Project _findProject() {
    return widget.projectRepository.findProject(widget.route.projectId);
  }

  Repository _findRepository() {
    final String address = widget.route.repositoryAddress;
    for (final Repository repository in _findProject().repositories) {
      if (repository.address == address) {
        return repository;
      }
    }
    throw StateError('the project has no repository $address');
  }

  RepositoryBranchLocation _locate(FilesFromRunner source, String branch) {
    return RepositoryBranchLocation(
      projectId: widget.route.projectId,
      repositoryAddress: widget.route.repositoryAddress,
      runnerId: source.runnerId,
      branch: branch,
    );
  }

  void _chooseRepository(String address) {
    widget.navigation.replaceRoute(
      ProjectFilesRoute(
        projectId: widget.route.projectId,
        repositoryAddress: address,
      ),
    );
  }

  void _chooseBranch(FilesFromRunner source, String branch) {
    widget.navigation.replaceRoute(
      ProjectFilesRoute(
        projectId: widget.route.projectId,
        repositoryAddress: widget.route.repositoryAddress,
        branch: branch,
        preferredRunnerId: source.runnerId,
      ),
    );
  }

  void _openFile(
    FilesFromRunner source,
    FileTreeController tree,
    String path,
  ) {
    widget.navigation.openRoute(
      RepositoryFileRoute(
        filesRoute: widget.route,
        source: source,
        branch: tree.location.branch,
        path: path,
        openFolders: tree.openFolders,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final Project project = _findProject();
    final String? problem = _problem;
    final RepositoryFileSource? source = _source;

    return AppPage(
      children: <Widget>[
        buildFilesPageHeader(
          backLabel: _canOpenProject(project) ? project.name : _taskLabel,
          runnerName: source is FilesFromRunner ? source.runnerName : null,
          onBack: () => _goBack(project),
        ),
        if (problem != null) FilesProblem(text: problem),
        ..._buildBody(project),
      ],
    );
  }

  bool _canOpenProject(Project project) {
    return widget.navigation.canOpen(ProjectRoute(project.id));
  }

  void _goBack(Project project) {
    if (_canOpenProject(project)) {
      widget.navigation.returnTo(ProjectRoute(project.id));
    } else {
      widget.navigation.closeRoute();
    }
  }

  List<Widget> _buildBody(Project project) {
    final RepositoryFileSource? source = _source;
    final Widget repositoryPicker = RepositoryPicker(
      repositories: project.repositories,
      chosenAddress: widget.route.repositoryAddress,
      onChosen: _chooseRepository,
    );

    switch (source) {
      case null:
        return <Widget>[
          FilePickers(repository: repositoryPicker, branch: null),
        ];
      case FilesWithoutRunner(:final List<RepositoryHolder> holders):
        return <Widget>[
          FilePickers(repository: repositoryPicker, branch: null),
          NoRunnerView(
            holders: holders,
            repositoryPath: describeRepositoryPath(
              widget.route.repositoryAddress,
            ),
            now: widget.clock.now(),
            onTryAgain: _tryAgain,
            onSeeRunners: widget.navigation.canOpen(_devicesRoute)
                ? () => widget.navigation.openRoute(_devicesRoute)
                : null,
          ),
        ];
      case FilesFromRunner():
        final FileTreeController? tree = _tree;
        return <Widget>[
          FilePickers(
            repository: repositoryPicker,
            branch: _buildBranchPicker(source),
          ),
          if (tree != null) _buildBrowser(source, tree),
        ];
    }
  }

  Widget? _buildBranchPicker(FilesFromRunner source) {
    final String? branch = _branch;
    if (branch == null) {
      return null;
    }
    return BranchPicker(
      entries: buildBranchEntries(source),
      chosenBranch: branch,
      onChosen: (String chosen) => _chooseBranch(source, chosen),
    );
  }

  Widget _buildBrowser(FilesFromRunner source, FileTreeController tree) {
    final Widget treeView = FileTreeView(
      controller: tree,
      currentPath: null,
      onOpenFile: (String path) => _openFile(source, tree, path),
    );
    if (!LayoutSize.of(context).isLarge) {
      return treeView;
    }

    return SplitLayout(
      start: treeView,
      end: ReadmeColumn(
        tree: tree,
        repositoryPath: describeRepositoryPath(widget.route.repositoryAddress),
      ),
    );
  }
}
