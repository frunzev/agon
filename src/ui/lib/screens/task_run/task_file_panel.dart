import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/rules/task_file_place.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/screens/files/file_content_view.dart';
import 'package:agent_orchestration/screens/files/file_reading.dart';
import 'package:agent_orchestration/screens/files/files_page_parts.dart';
import 'package:agent_orchestration/screens/files/no_runner_text.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';
import 'package:agent_orchestration/widgets/headed_panel.dart';

const String closeFileLabel = 'Close file';
const String _missingRepositoryProblem =
    'The project no longer has the repository of this file';
const String _missingBranchProblem = 'This run has no branch yet';

class TaskFilePanel extends StatefulWidget {
  const TaskFilePanel({
    required this.taskPath,
    required this.shownPath,
    required this.project,
    required this.branch,
    required this.runnerId,
    required this.fileRepository,
    required this.onClosed,
    super.key,
  });

  final String taskPath;
  final String shownPath;
  final Project? project;
  final String? branch;
  final DeviceId? runnerId;
  final FileRepository fileRepository;
  final VoidCallback onClosed;

  @override
  State<TaskFilePanel> createState() => _TaskFilePanelState();
}

class _TaskFilePanelState extends State<TaskFilePanel> {
  RepositoryFile? _file;
  String _repositoryPath = '';
  String? _problem;

  @override
  void initState() {
    super.initState();
    unawaited(_showFile());
  }

  @override
  Widget build(BuildContext context) {
    return HeadedPanel(
      icon: AppIconKind.file,
      title: Text(
        widget.shownPath,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: context.textStyles.small
            .merge(AppTextStyles.monospace)
            .copyWith(fontWeight: AppFontWeights.bold),
      ),
      actions: <Widget>[
        AppIconButton.panelHead(
          label: closeFileLabel,
          icon: AppIconKind.close,
          onPressed: widget.onClosed,
        ),
      ],
      body: Expanded(
        child: SingleChildScrollView(
          primary: false,
          padding: const EdgeInsets.all(AppSpacing.space3),
          child: _buildContent(),
        ),
      ),
    );
  }

  Widget _buildContent() {
    final RepositoryFile? file = _file;
    final String? problem = _problem;
    if (problem != null) {
      return FilesProblem(text: problem);
    }
    if (file == null) {
      return const SizedBox.shrink();
    }
    return FileContentView(file: file, repositoryPath: _repositoryPath);
  }

  Future<void> _showFile() async {
    final FileReading reading = await explainFileReading(_readFile());
    if (mounted) {
      setState(() {
        _file = reading.file;
        _problem = reading.problem;
      });
    }
  }

  Future<RepositoryFile> _readFile() async {
    final Project? project = widget.project;
    final RepositoryFilePlace? place = locateTaskFile(
      taskPath: widget.taskPath,
      repositories: project?.repositories ?? const <Repository>[],
    );
    if (project == null || place == null) {
      throw PeopleFacingRefusal(_missingRepositoryProblem);
    }
    final String? branch = widget.branch;
    if (branch == null) {
      throw PeopleFacingRefusal(_missingBranchProblem);
    }
    _repositoryPath = describeRepositoryPath(place.repositoryAddress);

    final RepositoryFileSource source = await widget.fileRepository
        .openRepository(
          projectId: project.id,
          repositoryAddress: place.repositoryAddress,
          preferredRunnerId: widget.runnerId,
        );
    switch (source) {
      case FilesWithoutRunner():
        throw PeopleFacingRefusal(describeNoRunnerTitle(_repositoryPath));
      case FilesFromRunner():
        return await widget.fileRepository.readFile(
          location: RepositoryBranchLocation(
            projectId: project.id,
            repositoryAddress: place.repositoryAddress,
            runnerId: source.runnerId,
            branch: branch,
          ),
          path: place.path,
        );
    }
  }
}
