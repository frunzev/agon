import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/list_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const ApprovalId _proposalId = ApprovalId('scenario-skill-change');
const List<DiffLine> _proposedLines = <DiffLine>[
  DiffLine(change: DiffLineChange.unchanged, text: 'Build the app.'),
  DiffLine(change: DiffLineChange.removed, text: 'Upload it by hand.'),
  DiffLine(change: DiffLineChange.added, text: 'Run every test.'),
  DiffLine(change: DiffLineChange.added, text: 'Upload it with the script.'),
];

const List<MainAgentUiStep> skillsSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'Agon creates the skill {string}',
    handler: _letAgonCreateSkill,
  ),
  MainAgentUiStep(
    pattern: 'the skills list shows {string}',
    handler: _checkSkillListed,
  ),
  MainAgentUiStep(
    pattern: 'an agent proposed new instructions for {string}',
    handler: _proposeInstructions,
  ),
  MainAgentUiStep(
    pattern: 'the user opens the approval',
    handler: _openProposal,
  ),
  MainAgentUiStep(
    pattern: 'the approval shows the added and removed lines',
    handler: _checkChangedLines,
  ),
];

Future<void> _letAgonCreateSkill(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.answerWithActions(<JsonObject>[
    <String, Object?>{
      'command': 'create_skill',
      ...buildAgonItemArguments(
        kind: AgonItemKind.skill,
        title: captures.texts.single,
        dependencies: world.dependencies,
      ),
    },
  ]);
  await world.writeToAgon('write a skill');
  await world.letAgonFinish();
}

Future<void> _checkSkillListed(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.skills));
  expect(
    find.descendant(
      of: find.byType(ResponsiveList),
      matching: find.text(captures.texts.single),
    ),
    findsOneWidget,
  );
}

Future<void> _proposeInstructions(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  proposeSkillChange(
    world,
    skillName: captures.texts.single,
    lines: _proposedLines,
  );
}

Future<void> _openProposal(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openProposedChange(world);

Future<void> _checkChangedLines(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expectChangedLines(world.tester, _proposedLines);
}

void proposeSkillChange(
  MainAgentUiWorld world, {
  required String skillName,
  required List<DiffLine> lines,
}) {
  world.replaceDependencies(
    buildDependenciesWithApprovals(<ApprovalRequest>[
      ApprovalRequest(
        id: _proposalId,
        runId: GalleryRunIds.release41,
        action: ImproveSkillAction(
          summary: 'New instructions',
          preview: SkillChangePreview(skillName: skillName, lines: lines),
        ),
        requestedBy: GalleryDeviceIds.macStudio,
        requestedAt: galleryNow,
        decision: null,
      ),
    ]),
  );
}

Future<void> openProposedChange(MainAgentUiWorld world) async {
  final ApprovalRequest proposal = world.dependencies.approvalRepository
      .listPendingApprovals()
      .single;
  await world.openApp(const SectionRoute(AppSection.approvals));

  await world.tester.tap(
    find.text(describeApprovalTitle(proposal.action, const <Workflow>[])),
  );
  await pumpFrames(world.tester);
}

void expectChangedLines(WidgetTester tester, List<DiffLine> lines) {
  for (final DiffLine line in lines) {
    final Finder shownLine = find.descendant(
      of: find.byType(ApprovalDialog),
      matching: find.text('${_findSign(line.change)} ${line.text}'),
    );
    expect(shownLine, findsOneWidget, reason: line.text);

    final Container lineBox = tester.widget(
      find.ancestor(of: shownLine, matching: find.byType(Container)).first,
    );
    final AppColors colors = tester.element(shownLine).colors;
    expect(lineBox.color, _findTint(line.change, colors), reason: line.text);
  }
}

String _findSign(DiffLineChange change) {
  return switch (change) {
    DiffLineChange.unchanged => ' ',
    DiffLineChange.added => '+',
    DiffLineChange.removed => '-',
  };
}

Color _findTint(DiffLineChange change, AppColors colors) {
  return switch (change) {
    DiffLineChange.unchanged => AppColors.transparent,
    DiffLineChange.added => colors.addedTint,
    DiffLineChange.removed => colors.dangerTint,
  };
}
