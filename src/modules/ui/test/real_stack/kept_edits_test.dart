import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/workflow_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/signed_workflows.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspace_listings.dart';
import 'support/stack_workspaces.dart';

const String _projectsTitle = 'Projects';
const String _workflowsTitle = 'Workflows';
const int _editCount = 3;
const int _nameNumbers = 100000;

String _pickName(Random random, String kind) {
  return '$kind-${random.nextInt(_nameNumbers)}';
}

Future<node.Project> _readNodeProject(
  WidgetTester tester, {
  required RealStack stack,
}) async {
  final List<node.ProjectView> projects = await executeOnNode(
    tester,
    stack: stack,
    command: node.ListProjectsCommand(workspaceId: stack.homeWorkspaceId),
  );
  return projects.single.project;
}

Future<Project> _createProjectInNewFolder(
  WidgetTester tester, {
  required RealStack stack,
  required String folderName,
}) async {
  final CheckedFolder folder = await askNode(
    tester,
    () => stack.dependencies.deviceRepository.createLocalFolder(
      parent: stack.workingDirectory.path,
      name: folderName,
    ),
  );
  expect(
    Directory('${stack.workingDirectory.path}/$folderName').existsSync(),
    isTrue,
  );
  return await askNode(
    tester,
    () => stack.dependencies.projectRepository.createProject(
      ProjectDraft(
        workspaceId: stack.homeWorkspaceId,
        name: folderName,
        repositories: <Repository>[
          Repository(
            address: folder.repository.address,
            defaultBranch: folder.repository.defaultBranch,
            agentAccess: AgentAccess.readOnly,
          ),
        ],
        approvalPolicy: null,
      ),
    ),
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_rename_workspace_property_the_node_and_the_rail_follow',
    (WidgetTester tester) async {
      final Random random = seededRandom(8120);
      final RealStack stack = await RealStack.openWithAccount(tester);

      for (int i = 0; i < _editCount; i += 1) {
        final String name = _pickName(random, 'space');
        await askNode(
          tester,
          () => stack.dependencies.workspaceRepository.renameWorkspace(
            workspaceId: stack.homeWorkspaceId,
            name: name,
          ),
        );

        await waitUntilShown(tester, findRailWorkspaceName(name));
        final List<node.WorkspaceView> kept = await listNodeWorkspaces(
          tester,
          stack: stack,
        );
        expect(kept.single.workspace.name, name);
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_project_edits_property_the_node_keeps_name_policy_and_access',
    (WidgetTester tester) async {
      final Random random = seededRandom(8121);
      final RealStack stack = await RealStack.openWithAccount(tester);
      final Project created = await _createProjectInNewFolder(
        tester,
        stack: stack,
        folderName: _pickName(random, 'folder'),
      );
      final ProjectRepository projects = stack.dependencies.projectRepository;
      await openRailSection(
        tester,
        label: _projectsTitle,
        pageTitle: _projectsTitle,
      );

      for (int i = 0; i < _editCount; i += 1) {
        final String name = _pickName(random, 'project');
        final ApprovalPolicy? policy = pickOne(random, <ApprovalPolicy?>[
          null,
          ...ApprovalPolicy.values,
        ]);
        final AgentAccess access = pickOne(random, AgentAccess.values);
        await askNode(
          tester,
          () => projects.updateProject(
            created.id,
            name: name,
            approvalPolicy: policy,
          ),
        );
        await askNode(
          tester,
          () => projects.updateRepository(
            created.id,
            Repository(
              address: created.repositories.single.address,
              defaultBranch: created.repositories.single.defaultBranch,
              agentAccess: access,
            ),
          ),
        );

        final node.Project kept = await _readNodeProject(tester, stack: stack);
        expect(kept.name, name);
        expect(kept.approvalPolicy, policy);
        expect(kept.repositories.single.agentAccess, access);
        await waitUntilShown(tester, find.text(name));
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_requirement_reviews_property_the_node_keeps_the_last_choice',
    (WidgetTester tester) async {
      final Random random = seededRandom(8122);
      final RealStack stack = await RealStack.openWithAccount(tester);
      final Project project = await _createProjectInNewFolder(
        tester,
        stack: stack,
        folderName: _pickName(random, 'folder'),
      );
      final RequirementReviewRepository reviews =
          stack.dependencies.requirementReviewRepository;
      final Map<RequirementKey, RequirementReviewChoice> expected =
          <RequirementKey, RequirementReviewChoice>{};

      for (int i = 0; i < _editCount * 2; i += 1) {
        final RequirementReviewChoice choice = RequirementReviewChoice(
          key: RequirementKey(
            repositoryAddress: project.repositories.single.address,
            feature: 'requirements/part_${random.nextInt(2)}.feature',
            scenario: 'Scenario ${random.nextInt(2)}',
          ),
          importance: pickOne(random, RequirementImportance.values),
          approved: random.nextBool(),
        );
        await askNode(
          tester,
          () => reviews.saveReview(projectId: project.id, choice: choice),
        );
        expected[choice.key] = choice;
      }

      final List<RequirementReview> kept = await askNode(
        tester,
        () => reviews.listReviews(project.id),
      );
      expect(kept, hasLength(expected.length));
      for (final RequirementReview review in kept) {
        expect(review.importance, expected[review.key]?.importance);
        expect(review.isApproved, expected[review.key]?.approved);
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_delete_workflow_property_only_the_deleted_one_goes',
    (WidgetTester tester) async {
      final Random random = seededRandom(8123);
      final RealStack stack = await RealStack.openWithAccount(tester);
      final List<SignedWorkflow> workflows = <SignedWorkflow>[];
      for (int i = 0; i < _editCount; i += 1) {
        workflows.add(
          await createAndSignWorkflow(
            tester,
            stack: stack,
            workflowName: 'workflow-$i',
          ),
        );
      }
      await openRailSection(
        tester,
        label: _workflowsTitle,
        pageTitle: _workflowsTitle,
      );
      final int deletedPosition = random.nextInt(_editCount);
      await waitUntilShown(tester, find.text('workflow-$deletedPosition'));

      await askNode(
        tester,
        () => stack.dependencies.workflowRepository.deleteWorkflow(
          workflows[deletedPosition].created.workflow.id,
        ),
      );

      await waitUntilGone(tester, find.text('workflow-$deletedPosition'));
      final List<node.WorkflowView> kept = await executeOnNode(
        tester,
        stack: stack,
        command: node.ListWorkflowsCommand(workspaceId: stack.homeWorkspaceId),
      );
      expect(
        <String>{
          for (final node.WorkflowView view in kept) view.workflow.name,
        },
        <String>{
          for (int i = 0; i < _editCount; i += 1)
            if (i != deletedPosition) 'workflow-$i',
        },
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
