import 'dart:io';

import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/stack_catalog.dart';
import 'support/stack_folders.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_site_projects.dart';
import 'support/stack_waiting.dart';

const String _projectsTitle = 'Projects';
const String _sitePath = 'example/site';
const String _docsAddress = 'github.com/example/docs';
const String _docsPath = 'example/docs';
const String _folderProjectName = 'billing';
const String _folderName = 'billing-ui';
const String _defaultBranch = 'main';

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_project_page_property_lists_the_repositories_of_the_node',
    (WidgetTester tester) async {
      final StackWithProject opened = await openStackWithSiteProject(tester);
      final RealStack stack = opened.stack;
      final node.Project project = opened.project;
      await openSectionItem(
        tester,
        sectionTitle: _projectsTitle,
        itemTitle: siteProjectName,
        pageTitle: siteProjectName,
      );
      expect(find.text(_sitePath), findsOneWidget);
      expect(find.text('1 repo · no tasks'), findsOneWidget);
      expect(find.text('Read and push'), findsOneWidget);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.CreateRepositoryCommand(
          projectId: project.id,
          repository: const node.Repository(
            address: _docsAddress,
            defaultBranch: _defaultBranch,
            agentAccess: node.AgentAccess.readOnly,
          ),
        ),
      );
      await waitUntilShown(tester, find.text(_docsPath));
      expect(find.text(_sitePath), findsOneWidget);
      expect(find.text('2 repos · no tasks'), findsOneWidget);
      expect(find.text('Read only'), findsOneWidget);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.RemoveRepositoryCommand(
          projectId: project.id,
          address: project.repositories.single.address,
        ),
      );
      await waitUntilGone(tester, find.text(_sitePath));
      expect(find.text(_docsPath), findsOneWidget);
      expect(find.text('1 repo · no tasks'), findsOneWidget);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_projects_screen_property_shows_a_project_of_a_local_folder',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      await openRailSection(
        tester,
        label: _projectsTitle,
        pageTitle: _projectsTitle,
      );
      await waitUntilShown(tester, find.text('No projects yet'));

      final Directory folder = await askNode(
        tester,
        () => createGitFolder(stack.workingDirectory, _folderName),
      );
      final node.CheckedLocalFolder checkedFolder = await executeOnNode(
        tester,
        stack: stack,
        command: node.CheckLocalFolderCommand(path: folder.path),
      );
      await createProjectOnNode(
        tester,
        stack: stack,
        projectName: _folderProjectName,
        repositoryAddress: checkedFolder.address,
      );

      await waitUntilShown(tester, find.text(_folderProjectName));
      expect(find.text(_folderName), findsOneWidget);
      await openSectionItem(
        tester,
        sectionTitle: _projectsTitle,
        itemTitle: _folderProjectName,
        pageTitle: _folderProjectName,
      );
      expect(find.text(_folderName), findsOneWidget);
      expect(find.text('on $appDeviceName'), findsOneWidget);
      expect(
        checkedFolder.address,
        'local:${stack.appDeviceId.value}:${folder.path}',
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
