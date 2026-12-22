import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects/first_project_name.dart';

import 'support/real_stack.dart';
import 'support/stack_navigation.dart';
import 'support/stack_waiting.dart';

const String _createProjectLabel = 'Create project';
const String _projectsTitle = 'Projects';
const String _missingProjectProblem = 'Create a project before adding tasks';
const Map<String, String> _newWorkButtons = <String, String>{
  'Tasks': 'New task',
  'Jobs': 'New job',
};

List<Project> _listHomeProjects(RealStack stack) {
  return stack.dependencies.projectRepository.listProjects(
    stack.homeWorkspaceId,
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_new_work_property_without_a_project_opens_its_own_form',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      expect(_listHomeProjects(stack), isEmpty);

      for (final MapEntry<String, String> section in _newWorkButtons.entries) {
        await openRailSection(
          tester,
          label: section.key,
          pageTitle: section.key,
        );
        await tapAndWait(
          tester,
          find.text(section.value).first,
          expected: findPageTitle(section.value),
        );
        await waitUntilTrue(
          tester,
          description: 'a project made for ${section.value}',
          isReached: () => _listHomeProjects(stack).isNotEmpty,
        );

        expect(tester.takeException(), isNull, reason: section.value);
        expect(find.text(_createProjectLabel), findsNothing);
        expect(find.textContaining(_missingProjectProblem), findsNothing);
      }

      expect(_listHomeProjects(stack).single.name, firstProjectName);
      await openRailSection(
        tester,
        label: _projectsTitle,
        pageTitle: _projectsTitle,
      );
      await waitUntilShown(tester, find.text(firstProjectName));
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
