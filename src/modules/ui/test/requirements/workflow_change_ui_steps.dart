import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/builder_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'workflows_ui_dependencies.dart';
import 'workflows_ui_screens.dart';
import 'workflows_ui_world.dart';

const ApprovalId _signingRequestId = ApprovalId('signing-request');

List<node.DiffLine> _listChangedLines(String key, StepCaptures captures) {
  final [String step, String before, String after] = captures.texts;
  return <node.DiffLine>[
    node.DiffLine(
      change: node.DiffLineChange.unchanged,
      text: '  - name: $step',
    ),
    node.DiffLine(
      change: node.DiffLineChange.removed,
      text: '    $key: $before',
    ),
    node.DiffLine(change: node.DiffLineChange.added, text: '    $key: $after'),
  ];
}

Future<void> changeModel(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.changedLines = _listChangedLines('model', captures);
}

Future<void> addStep(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.changedLines = <node.DiffLine>[
    node.DiffLine(
      change: node.DiffLineChange.added,
      text: '  - name: ${captures.texts.first}',
    ),
  ];
}

Future<void> changeTimeLimit(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.changedLines = _listChangedLines('timeout', captures);
}

Future<void> addSite(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String step, String site] = captures.texts;
  world.changedLines = <node.DiffLine>[
    node.DiffLine(
      change: node.DiffLineChange.unchanged,
      text: '  - name: $step',
    ),
    node.DiffLine(
      change: node.DiffLineChange.added,
      text: '    egress: ["$site"]',
    ),
  ];
}

Future<void> signDaysAgo(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.signedAt = galleryNow.subtract(
    Duration(days: captures.numbers.single),
  );
}

Future<void> checkPageSays(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(captures.texts.single, findRichText: true), findsOneWidget);
}

Future<void> openChange(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Workflow workflow = _buildSignedWorkflow(
    workflowName: captures.texts.single,
    signedAt: world.signedAt,
  );
  await pumpApp(
    world.tester,
    size: tallDesktopSize,
    route: WorkflowChangeRoute(workflow.id),
    dependencies: _buildChangeDependencies(world, workflow),
  );
}

Workflow _buildSignedWorkflow({
  required String workflowName,
  required DateTime? signedAt,
}) {
  final Workflow workflow = buildScenarioWorkflow(
    workflowName: workflowName,
    agents: const <ScenarioAgent>[],
  );
  return workflow.withSignature(
    WorkflowSignature(
      signedBy: GalleryDeviceIds.airLaptop,
      signature: const <int>[],
      signedDocument: '',
      signedAt: signedAt,
    ),
  );
}

AppDependencies _buildChangeDependencies(
  WorkflowsUiWorld world,
  Workflow workflow,
) {
  final WorkflowChange change = WorkflowChange(
    workflowId: workflow.id,
    changedBy: null,
    changedAt: null,
    summary: summarizeDocumentChanges(world.changedLines),
    differences: listDocumentDifferences(world.changedLines),
    signedDocument: '',
    changedDocument: '',
    signedVersionRuns: true,
  );
  return buildWorkflowBuilderDependencies(
    runnerNames: const <String>[],
    workflows: <Workflow>[workflow],
    changes: <WorkflowChange>[change],
  );
}

Future<void> waitForSignature(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.unsignedWorkflowName = captures.texts.single;
}

Future<void> openApprovals(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Workflow workflow = _buildSignedWorkflow(
    workflowName: world.unsignedWorkflowName,
    signedAt: world.signedAt,
  );
  final AppDependencies dependencies = _buildChangeDependencies(
    world,
    workflow,
  );
  final FakeApprovalRepository approvals = FakeApprovalRepository(
    approvals: <ApprovalRequest>[
      ApprovalRequest(
        id: _signingRequestId,
        runId: null,
        action: SignWorkflowAction(workflowId: workflow.id),
        requestedBy: GalleryDeviceIds.airLaptop,
        requestedAt: galleryNow,
        decision: null,
      ),
    ],
  );
  await openScenarioSection(
    world.tester,
    route: const SectionRoute(AppSection.approvals),
    dependencies: replaceRepositories(
      dependencies,
      approvalRepository: approvals,
    ),
  );
}

Future<void> checkChangeSays(
  WorkflowsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String text in captures.texts) {
    expect(
      find.descendant(
        of: find.byType(FactList),
        matching: find.text(text, findRichText: true),
      ),
      findsOneWidget,
    );
  }
}
