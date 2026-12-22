import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/chat_repository.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/screens/requirements/requirements_board.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/split_layout.dart';

const String _pageTitle = 'Requirements';
const String _sendLabel = 'Send';
const String _startChatLabel = 'Start a chat';

class ProjectRequirementsScreen extends StatefulWidget {
  const ProjectRequirementsScreen({
    required this.route,
    required this.projectRepository,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.taskRepository,
    required this.chatRepository,
    required this.navigation,
    super.key,
  });

  final ProjectRequirementsRoute route;
  final ProjectRepository projectRepository;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final TaskRepository taskRepository;
  final ChatRepository chatRepository;
  final AppNavigation navigation;

  @override
  State<ProjectRequirementsScreen> createState() =>
      _ProjectRequirementsScreenState();
}

class _ProjectRequirementsScreenState
    extends State<ProjectRequirementsScreen> {
  RunId? _chatRunId;

  Project get _project =>
      widget.projectRepository.findProject(widget.route.projectId);

  @override
  void initState() {
    super.initState();
    _chatRunId = findLatestRequirementsRun(
      taskRepository: widget.taskRepository,
      projectId: widget.route.projectId,
    );
  }

  Future<RunId> _startChat() async {
    final RunId runId = await startRequirementsChat(
      taskRepository: widget.taskRepository,
      project: _project,
    );
    if (mounted) {
      setState(() => _chatRunId = runId);
    }
    return runId;
  }

  Future<void> _sendToAgent(String text) async {
    final RunId runId = _chatRunId ?? await _startChat();
    await widget.chatRepository.sendMessage(runId, text);
  }

  Future<ActionOutcome> _sendTypedMessage(String text) {
    final RunId? runId = _chatRunId;
    if (runId == null) {
      return Future<ActionOutcome>.value(ActionOutcome.refused);
    }
    return runShowingRefusal(
      context: context,
      title: requirementsChatTitle,
      actionLabel: _sendLabel,
      action: () => widget.chatRepository.sendMessage(runId, text),
    );
  }

  Future<void> _startChatShowingRefusal() async {
    await runShowingRefusal(
      context: context,
      title: requirementsChatTitle,
      actionLabel: _startChatLabel,
      action: _startChat,
    );
  }

  @override
  Widget build(BuildContext context) {
    final Project project = _project;
    return AppPage(
      children: <Widget>[
        PageHeader(
          title: _pageTitle,
          summary: <TextSegment>[TextSegment(project.name)],
          backLink: BackLink(
            label: project.name,
            onPressed: () =>
                widget.navigation.returnTo(ProjectRoute(project.id)),
          ),
        ),
        SplitLayout(
          proportion: SplitProportion.wideStart,
          start: RequirementsBoard(
            project: project,
            fileRepository: widget.fileRepository,
            requirementReviewRepository: widget.requirementReviewRepository,
            onSendToAgent: _sendToAgent,
          ),
          end: RequirementsChatPanel(
            runId: _chatRunId,
            taskRepository: widget.taskRepository,
            chatRepository: widget.chatRepository,
            onStart: () => unawaited(_startChatShowingRefusal()),
            onSend: _sendTypedMessage,
          ),
        ),
      ],
    );
  }
}
