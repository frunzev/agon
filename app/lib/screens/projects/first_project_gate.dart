import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/screens/projects/first_project_views.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/task_form/submit_refusal.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

typedef ProjectMaking = Future<Project> Function();

class FirstProjectGate extends StatefulWidget {
  const FirstProjectGate({
    required this.makeProject,
    required this.projectRepository,
    required this.workspaceRepository,
    required this.backLink,
    required this.buildWork,
    super.key,
  });

  final ProjectMaking makeProject;
  final ProjectRepository projectRepository;
  final WorkspaceRepository workspaceRepository;
  final BackLink backLink;
  final WidgetBuilder buildWork;

  @override
  State<FirstProjectGate> createState() => _FirstProjectGateState();
}

class _FirstProjectGateState extends State<FirstProjectGate> {
  bool _isMaking = false;
  SubmitRefusal? _refusal;

  @override
  void initState() {
    super.initState();
    if (!_hasProjectInCurrentWorkspace()) {
      _isMaking = true;
      WidgetsBinding.instance.addPostFrameCallback(_makeProjectAfterFrame);
    }
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        widget.projectRepository,
        widget.workspaceRepository,
      ]),
      builder: _buildGatedPage,
    );
  }

  Widget _buildGatedPage(BuildContext context, Widget? _) {
    if (_hasProjectInCurrentWorkspace()) {
      return widget.buildWork(context);
    }
    if (_isMaking) {
      return MakingFirstProjectPage(backLink: widget.backLink);
    }
    return MissingFirstProjectPage(
      backLink: widget.backLink,
      refusal: _refusal,
      onTriedAgain: _tryAgain,
    );
  }

  bool _hasProjectInCurrentWorkspace() {
    final List<Project> projects = widget.projectRepository.listProjects(
      widget.workspaceRepository.currentWorkspace().id,
    );
    return projects.isNotEmpty;
  }

  void _makeProjectAfterFrame(Duration _) {
    if (!mounted) {
      return;
    }
    unawaited(_makeProject());
  }

  void _tryAgain() {
    if (_isMaking) {
      return;
    }

    setState(() {
      _isMaking = true;
      _refusal = null;
    });
    unawaited(_makeProject());
  }

  Future<void> _makeProject() async {
    SubmitRefusal? refusal;
    try {
      refusal = await catchRefusal(
        actionLabel: makeFirstProjectLabel,
        action: widget.makeProject,
      );
    } finally {
      if (mounted) {
        setState(() {
          _isMaking = false;
          _refusal = refusal;
        });
      }
    }
  }
}
