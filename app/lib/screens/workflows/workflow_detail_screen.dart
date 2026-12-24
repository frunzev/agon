import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_graph.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/chat/work_fold.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_preview.dart';
import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/screens/workflows/workflow_quick_start.dart';
import 'package:agent_orchestration/screens/workflows/workflow_step_panel.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/code_block.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/split_layout.dart';

const String signWorkflowLabel = 'Sign';
const String reviewChangeLabel = 'Review the change';
const String showSourceLabel = 'Show the source';
const SectionRoute _workflowsRoute = SectionRoute(AppSection.workflows);

class WorkflowDetailScreen extends StatefulWidget {
  const WorkflowDetailScreen({
    required this.workflowId,
    required this.dependencies,
    required this.navigation,
    super.key,
  });

  final WorkflowId workflowId;
  final AppDependencies dependencies;
  final AppNavigation navigation;

  @override
  State<WorkflowDetailScreen> createState() => _WorkflowDetailScreenState();
}

class _WorkflowDetailScreenState extends State<WorkflowDetailScreen> {
  bool _isBusy = false;
  WorkflowAgentId? _selectedStepId;

  AppDependencies get _dependencies => widget.dependencies;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        _dependencies.workflowRepository,
        _dependencies.runnerRepository,
        _dependencies.deviceRepository,
        _dependencies.agentCatalogRepository,
        _dependencies.skillRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final WorkflowId workflowId = widget.workflowId;
    final AppNavigation navigation = widget.navigation;
    final Workflow workflow = _dependencies.workflowRepository.findWorkflow(
      workflowId,
    );
    final DeviceNames deviceNames = DeviceNames(
      _dependencies.deviceRepository.listDevices(),
    );
    final WorkflowSignature? signature = workflow.signature;
    final SignatureState signatureState = findSignatureState(
      workflow,
      _dependencies.workflowRepository.findPendingChange(workflowId),
    );

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: workflow.name,
          summary: <TextSegment>[
            TextSegment(
              describeSignedSummary(
                workflow: workflow,
                workspaces: _dependencies.workspaceRepository.listWorkspaces(),
                deviceNames: deviceNames,
                now: _dependencies.clock.now(),
              ),
            ),
          ],
          backLink: BackLink(
            label: 'Workflows',
            onPressed: () => navigation.returnTo(_workflowsRoute),
          ),
          actions: <Widget>[_buildMainAction(workflow, signatureState)],
        ),
        if (workflow.agents.isNotEmpty) _buildSteps(workflow, deviceNames),
        if (signature != null)
          WorkFold.closed(
            title: showSourceLabel,
            lines: <Widget>[
              CodeBlock(lines: splitDocumentLines(signature.signedDocument)),
            ],
          ),
      ],
    );
  }

  Widget _buildSteps(Workflow workflow, DeviceNames deviceNames) {
    final WorkflowAgentId? selectedStepId = _selectedStepId;
    final WorkflowAgent? selectedStep = selectedStepId == null
        ? null
        : workflow.findAgentIfPresent(selectedStepId);
    final WorkflowAgent shownStep =
        selectedStep ?? orderAgents(workflow).first;

    return SplitLayout(
      proportion: SplitProportion.widestStart,
      start: WorkflowPreview(
        steps: workflow.agents,
        connections: workflow.connections,
        deviceNames: deviceNames,
        catalog: _dependencies.agentCatalogRepository.catalog,
        selectedStepId: shownStep.id,
        onStepPressed: (WorkflowAgentId stepId) =>
            setState(() => _selectedStepId = stepId),
      ),
      end: WorkflowStepPanel(
        key: ValueKey<WorkflowAgentId>(shownStep.id),
        step: shownStep,
        dependencies: _dependencies,
        onChanged: (WorkflowAgent changedStep) =>
            unawaited(_changeStep(workflow, changedStep)),
      ),
    );
  }

  Future<void> _changeStep(Workflow workflow, WorkflowAgent changedStep) {
    return runShowingRefusal(
      context: context,
      title: workflow.name,
      actionLabel: changeSettingLabel,
      action: () => _dependencies.workflowRepository.saveWorkflow(
        workflow.withAgent(changedStep),
      ),
    );
  }

  Widget _buildMainAction(Workflow workflow, SignatureState state) {
    switch (state) {
      case SignatureState.signed:
        return AppButton.primary(
          label: startNowLabel,
          icon: AppIconKind.play,
          onPressed: _isBusy ? null : () => unawaited(_startNow(workflow)),
        );
      case SignatureState.notSignedYet:
        return AppButton.primary(
          label: signWorkflowLabel,
          onPressed: _isBusy ? null : () => unawaited(_sign(workflow)),
        );
      case SignatureState.changedNotSigned:
        return AppButton.primary(
          label: reviewChangeLabel,
          onPressed: () =>
              widget.navigation.openRoute(WorkflowChangeRoute(workflow.id)),
        );
    }
  }

  Future<void> _sign(Workflow workflow) async {
    setState(() => _isBusy = true);
    await runShowingRefusal(
      context: context,
      title: workflow.name,
      actionLabel: signWorkflowLabel,
      action: () => _dependencies.workflowRepository.signWorkflow(workflow.id),
    ).whenComplete(_stopBeingBusy);
  }

  Future<void> _startNow(Workflow workflow) async {
    if (_isBusy) {
      return;
    }

    final AppNavigation navigation = widget.navigation;
    final WorkspaceId workspaceId = _dependencies.workspaceRepository
        .currentWorkspace()
        .id;
    final List<Project> projects = _dependencies.projectRepository
        .listProjects(workspaceId);
    if (projects.isEmpty) {
      navigation.askAgon();
      return;
    }

    final AppRoute detailPage = navigation.currentRoute;
    setState(() => _isBusy = true);
    final Future<RunId> startedRun = startWorkflowNow(
      taskRepository: _dependencies.taskRepository,
      workflow: workflow,
      projectId: projects.first.id,
    );
    final ActionOutcome outcome = await runShowingRefusal(
      context: context,
      title: workflow.name,
      actionLabel: startNowLabel,
      action: () => startedRun,
    ).whenComplete(_stopBeingBusy);

    final bool isDetailPageShown = navigation.currentRoute == detailPage;
    if (outcome == ActionOutcome.done && isDetailPageShown) {
      navigation.openRoute(TaskRunRoute(await startedRun));
    }
  }

  void _stopBeingBusy() {
    if (mounted) {
      setState(() => _isBusy = false);
    }
  }
}
