import 'dart:async';

import 'package:agent_orchestration/features/workflows/design_workflow/document_lines.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/start_project_menu.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_preview.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_steps_layout.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_text.dart';
import 'package:agent_orchestration/shared/chat/work_fold.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_graph.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/setting_saves.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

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
  bool _isChoosingProject = false;
  WorkflowAgentId? _selectedStepId;
  Workflow? _lastSaved;
  late final SettingSaves<Workflow> _saves = SettingSaves<Workflow>(
    onChanged: _showLatest,
  );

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
          actions: _buildActions(workflow, signatureState),
        ),
        if (workflow.agents.isNotEmpty)
          _buildSteps(_saves.findLatest(workflow), deviceNames),
        if (signature != null)
          WorkFold.closed(
            title: showSourceLabel,
            lines: <Widget>[
              CodeBlock.wrapped(
                lines: splitDocumentLines(signature.signedDocument),
              ),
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

    return WorkflowStepsLayout(
      map: WorkflowPreview(
        steps: workflow.agents,
        connections: workflow.connections,
        deviceNames: deviceNames,
        catalog: _dependencies.agentCatalogRepository.catalog,
        selectedStepId: shownStep.id,
        onStepPressed: (WorkflowAgentId stepId) =>
            setState(() => _selectedStepId = stepId),
      ),
      stepPanel: WorkflowStepPanel(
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
      action: () => _saves.save(workflow.withAgent(changedStep), _saveChoice),
    );
  }

  Future<void> _saveChoice(Workflow chosen) async {
    _lastSaved = await _dependencies.workflowRepository.saveWorkflow(chosen);
  }

  void _showLatest() {
    if (mounted) {
      setState(() {});
    }
  }

  List<Widget> _buildActions(Workflow workflow, SignatureState state) {
    return switch (state) {
      SignatureState.signed => <Widget>[_buildStartButton(workflow)],
      SignatureState.notSignedYet => <Widget>[
        AppButton.primary(
          label: signWorkflowLabel,
          onPressed: _isBusy ? null : () => unawaited(_sign(workflow)),
        ),
      ],
      SignatureState.changedNotSigned => <Widget>[
        AppButton.secondary(
          label: reviewChangeLabel,
          onPressed: () =>
              widget.navigation.openRoute(WorkflowChangeRoute(workflow.id)),
        ),
        _buildStartButton(workflow),
      ],
    };
  }

  Widget _buildStartButton(Workflow workflow) {
    return Builder(
      builder: (BuildContext buttonContext) => AppButton.primary(
        label: startNowLabel,
        icon: AppIconKind.play,
        onPressed: _isBusy || _saves.isSaving
            ? null
            : () => unawaited(_startNow(buttonContext, workflow)),
      ),
    );
  }

  Future<void> _sign(Workflow workflow) async {
    setState(() => _isBusy = true);
    await runShowingRefusal(
      context: context,
      title: workflow.name,
      actionLabel: signWorkflowLabel,
      action: () => _signWhenSaved(workflow),
    ).whenComplete(_stopBeingBusy);
  }

  Future<void> _signWhenSaved(Workflow shown) async {
    final bool isChoiceUnsaved = _saves.isSaving;
    await _saves.waitUntilSaved();
    final Workflow signable = isChoiceUnsaved ? _lastSaved ?? shown : shown;
    await _dependencies.workflowRepository.signWorkflow(signable);
  }

  Future<void> _startNow(BuildContext buttonContext, Workflow workflow) async {
    if (_isBusy || _isChoosingProject) {
      return;
    }

    final WorkspaceId workspaceId = _dependencies.workspaceRepository
        .currentWorkspace()
        .id;
    final List<Project> projects = _dependencies.projectRepository
        .listProjects(workspaceId);
    if (projects.isEmpty) {
      widget.navigation.askAgon();
      return;
    }

    _isChoosingProject = true;
    final ProjectId? projectId = await chooseStartProject(
      buttonContext: buttonContext,
      projects: projects,
    ).whenComplete(() => _isChoosingProject = false);
    if (projectId != null && mounted) {
      await _startIn(projectId, workflow);
    }
  }

  Future<void> _startIn(ProjectId projectId, Workflow workflow) async {
    setState(() => _isBusy = true);
    final Future<RunId> startedRun = startWorkflowNow(
      taskRepository: _dependencies.taskRepository,
      workflow: workflow,
      projectId: projectId,
    );
    final ActionOutcome outcome = await runShowingRefusal(
      context: context,
      title: workflow.name,
      actionLabel: startNowLabel,
      action: () => startedRun,
    ).whenComplete(_stopBeingBusy);

    final AppNavigation navigation = widget.navigation;
    final bool isDetailPageShown =
        navigation.currentRoute == WorkflowDetailRoute(workflow.id);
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
