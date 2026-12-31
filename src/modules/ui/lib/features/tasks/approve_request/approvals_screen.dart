import 'dart:async';

import 'package:agent_orchestration/features/tasks/answer_question/api.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approval_review.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/features/tasks/confirm_work/api.dart';
import 'package:agent_orchestration/features/tasks/run_task/api.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/approval_repository.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/run_label_lookup.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

const List<String> _columnLabels = <String>['Request', 'From', 'Asked', ''];
const String _reviewLabel = 'Review';
const String _taskIsElsewhere =
    'This task is in another workspace. Switch to it first.';
const String _workflowIsElsewhere =
    'This workflow is in another workspace. Switch to it first.';
const String questionsSectionTitle = 'Questions for you';
const String approvalsSectionTitle = 'Waiting for your approval';

int _compareNewestFirst(ApprovalRequest first, ApprovalRequest second) {
  return second.requestedAt.compareTo(first.requestedAt);
}

class ApprovalsScreen extends StatelessWidget {
  const ApprovalsScreen({
    required this.approvalRepository,
    required this.personStepRepository,
    required this.unconfirmedWorkRepository,
    required this.taskRepository,
    required this.workflowRepository,
    required this.deviceRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final ApprovalRepository approvalRepository;
  final PersonStepRepository personStepRepository;
  final UnconfirmedWorkRepository unconfirmedWorkRepository;
  final TaskRepository taskRepository;
  final WorkflowRepository workflowRepository;
  final DeviceRepository deviceRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        approvalRepository,
        personStepRepository,
        unconfirmedWorkRepository,
        taskRepository,
        workflowRepository,
        deviceRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final List<ApprovalRequest> pending = List<ApprovalRequest>.of(
      approvalRepository.listPendingApprovals(),
    )..sort(_compareNewestFirst);
    final List<OpenPersonStep> questions = personStepRepository
        .listOpenPersonSteps();
    final List<UnconfirmedItem> unconfirmed = unconfirmedWorkRepository
        .listUnconfirmed();
    if (pending.isEmpty && questions.isEmpty && unconfirmed.isEmpty) {
      return const AppPage(
        children: <Widget>[
          PageHeader(title: 'Approvals'),
          EmptyState(
            title: 'No approvals waiting',
            message:
                'When an agent asks to do something that needs your approval, '
                'the request waits here.',
            action: null,
          ),
        ],
      );
    }

    final DeviceNames deviceNames = DeviceNames(
      deviceRepository.listDevices(),
    );

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: 'Approvals',
          summary: <TextSegment>[
            if (pending.isNotEmpty || questions.isNotEmpty)
              TextSegment(
                describeWaitingWork(
                  approvalCount: pending.length,
                  questionCount: questions.length,
                ),
              ),
          ],
        ),
        if (questions.isNotEmpty) _buildQuestions(questions),
        if (pending.isNotEmpty && questions.isEmpty && unconfirmed.isEmpty)
          _buildApprovalList(context, pending, deviceNames),
        if (pending.isNotEmpty &&
            (questions.isNotEmpty || unconfirmed.isNotEmpty))
          PageSection(
            title: approvalsSectionTitle,
            children: <Widget>[
              _buildApprovalList(context, pending, deviceNames),
            ],
          ),
        ...buildUnconfirmedSections(
          items: unconfirmed,
          repository: unconfirmedWorkRepository,
        ),
      ],
    );
  }

  Widget _buildApprovalList(
    BuildContext context,
    List<ApprovalRequest> pending,
    DeviceNames deviceNames,
  ) {
    return ResponsiveList(
      columns: buildStandardColumns(_columnLabels),
      rows: <ListRowData>[
        for (final ApprovalRequest request in pending)
          _buildRow(context, request, deviceNames),
      ],
    );
  }

  Widget _buildQuestions(List<OpenPersonStep> questions) {
    final PersonStepQuestions builder = PersonStepQuestions(
      taskRepository: taskRepository,
      workflowRepository: workflowRepository,
      personStepRepository: personStepRepository,
      onRunOpened: (RunId runId) => navigation.openRoute(TaskRunRoute(runId)),
    );
    final DateTime now = clock.now();

    return PageSection(
      title: questionsSectionTitle,
      children: <Widget>[
        for (final OpenPersonStep question in questions)
          builder.buildCardInApprovals(openStep: question, now: now),
      ],
    );
  }

  ListRowData _buildRow(
    BuildContext context,
    ApprovalRequest request,
    DeviceNames deviceNames,
  ) {
    final List<Workflow> workflows = workflowRepository.listWorkflows();
    final ApprovalAction action = request.action;
    final WorkflowChange? change = action is SignWorkflowAction
        ? workflowRepository.findPendingChange(action.workflowId)
        : null;
    final ItemAction review = ItemAction(
      label: _reviewLabel,
      onSelected: () => _openRequest(context, request),
    );

    return ListRowData(
      key: ValueKey<ApprovalId>(request.id),
      lead: RowLead(
        icon: chooseApprovalIcon(action),
        tone: RowLeadTone.attention,
      ),
      main: ListRowMain(
        title: describeApprovalTitle(action, workflows),
        subtitle: describeApprovalContext(
          action: action,
          runLabel: _describeRunLabel(request.runId, workflows),
          change: change,
        ),
      ),
      meta: <Widget>[
        MixedText(<TextSegment>[
          TextSegment.monospace(
            deviceNames.describeDevice(request.requestedBy),
          ),
        ]),
        Text(describeTimeSince(request.requestedAt, clock.now())),
      ],
      end: const RowAction(label: _reviewLabel),
      onTap: review.onSelected,
      menuActions: <ItemAction>[review],
    );
  }

  String? _describeRunLabel(RunId? runId, List<Workflow> workflows) {
    if (runId == null) {
      return null;
    }
    return findRunLabel(
      runId: runId,
      taskRepository: taskRepository,
      workflows: workflows,
    );
  }

  void _openRequest(BuildContext context, ApprovalRequest request) {
    final RunId? runId = request.runId;
    final ApprovalAction action = request.action;

    if (action is SignWorkflowAction) {
      _openPage(context, action, () => _openChange(action.workflowId));
    } else if (action is ImproveSkillAction || runId == null) {
      unawaited(_reviewHere(context, request));
    } else {
      _openPage(context, action, () => _openRun(runId));
    }
  }

  void _openPage(
    BuildContext context,
    ApprovalAction action,
    PersonAction openPage,
  ) {
    final Future<ActionOutcome> opening = runShowingRefusal(
      context: context,
      title: describeApprovalTitle(action, workflowRepository.listWorkflows()),
      actionLabel: _reviewLabel,
      action: openPage,
    );
    unawaited(opening);
  }

  Future<void> _openChange(WorkflowId workflowId) async {
    final bool isInThisWorkspace = workflowRepository.listWorkflows().any(
      (Workflow workflow) => workflow.id == workflowId,
    );
    if (!isInThisWorkspace) {
      throw PeopleFacingRefusal(_workflowIsElsewhere);
    }
    navigation.openRoute(WorkflowChangeRoute(workflowId));
  }

  Future<void> _openRun(RunId runId) async {
    final List<Workflow> workflows = workflowRepository.listWorkflows();
    if (_describeRunLabel(runId, workflows) == null) {
      throw PeopleFacingRefusal(_taskIsElsewhere);
    }
    navigation.openRoute(TaskRunRoute(runId));
  }

  Future<void> _reviewHere(BuildContext context, ApprovalRequest request) {
    final ApprovalReview review = ApprovalReview(
      approvalRepository: approvalRepository,
      workflowRepository: workflowRepository,
      deviceRepository: deviceRepository,
      clock: clock,
    );
    final String? runLabel = _describeRunLabel(
      request.runId,
      workflowRepository.listWorkflows(),
    );
    return review.review(
      context: context,
      request: request,
      runLabel: runLabel,
    );
  }
}
