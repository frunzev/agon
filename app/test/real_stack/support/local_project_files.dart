import 'package:flutter_test/flutter_test.dart';

import 'stack_navigation.dart';
import 'stack_waiting.dart';
import 'task_steps.dart';

const String _projectsLabel = 'Projects';
const String _browseFilesLabel = 'Browse files';
const String _filesPageTitle = 'Files';

Future<void> openLocalProjectFiles(WidgetTester tester) async {
  await openRailSection(
    tester,
    label: _projectsLabel,
    pageTitle: _projectsLabel,
  );
  await tapAndWait(
    tester,
    find.text(localProjectName),
    expected: findPageTitle(localProjectName),
  );
  await tapAndWait(
    tester,
    find.text(_browseFilesLabel),
    expected: findPageTitle(_filesPageTitle),
  );
}
