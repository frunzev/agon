import 'package:flutter_test/flutter_test.dart';

import 'stack_navigation.dart';
import 'stack_waiting.dart';
import 'task_steps.dart';

const String _projectsLabel = 'Projects';
const String _browseFilesLabel = 'Browse files';
const String _filesPageTitle = 'Files';

Future<void> openLocalProjectFiles(WidgetTester tester) async {
  await openSectionItem(
    tester,
    sectionTitle: _projectsLabel,
    itemTitle: localProjectName,
    pageTitle: localProjectName,
  );
  await tapAndWait(
    tester,
    find.byTooltip(_browseFilesLabel),
    expected: findPageTitle(_filesPageTitle),
  );
}
