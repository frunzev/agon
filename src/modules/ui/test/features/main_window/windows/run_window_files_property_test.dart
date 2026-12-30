import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/repository_file_screen.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_files.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';
import '../../../support/run_window_harness.dart';
import '../../../support/widget_harness.dart';
import '../../projects/browse_files/file_tree_view_inputs.dart';
import '../../projects/browse_files/files_screen_pumps.dart';

const ProjectFilesRoute _filesRoute = ProjectFilesRoute(
  projectId: GalleryProjectIds.acmeApp,
  repositoryAddress: galleryAppRepositoryAddress,
);

List<RepositoryFileRoute> _listTextFileRoutes() {
  final FilesFromRunner source =
      galleryFileSources[galleryAppRepositoryAddress]! as FilesFromRunner;
  return <RepositoryFileRoute>[
    for (final FakeRepositoryFile file in galleryRepositoryFiles)
      if (file.repositoryAddress == galleryAppRepositoryAddress &&
          file.preview is TextFilePreview)
        RepositoryFileRoute(
          filesRoute: _filesRoute,
          source: source,
          branch: source.branches.first,
          path: file.path,
        ),
  ];
}

Future<AppNavigation> _openRunWindow(WidgetTester tester) {
  return pumpRunWindow(
    tester,
    runId: GalleryRunIds.release42,
    dependencies: buildGalleryDependencies(),
    onTopSwitch: RecordingOnTopSwitch(),
  );
}

void main() {
  testWidgets('test_run_window_screen_property_shows_the_opened_file', (
    WidgetTester tester,
  ) async {
    final AppNavigation navigation = await _openRunWindow(tester);

    for (final RepositoryFileRoute fileRoute in _listTextFileRoutes()) {
      final String path = fileRoute.path;
      navigation.openRoute(fileRoute);
      await pumpFrames(tester);

      final RepositoryFileScreen shown = tester.widget(
        find.byType(RepositoryFileScreen),
      );
      expect(shown.route, fileRoute, reason: path);
      expect(find.byType(TaskRunScreen), findsNothing, reason: path);
      expect(tester.takeException(), isNull, reason: path);
    }
  });

  testWidgets('test_run_window_screen_property_open_folders_stay_open', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(5311206);
    final List<RepositoryFileRoute> fileRoutes = _listTextFileRoutes();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await _openRunWindow(tester);
      useViewSize(tester, desktopSize);
      navigation.openRoute(pickOne(random, fileRoutes));
      await pumpFrames(tester);
      await openRandomFolders(tester, random);
      await pumpFrames(tester);
      final List<String> shownBefore = readShownTreePaths(tester);
      openFileFromTree(tester, navigation, pickOne(random, fileRoutes).path);
      await tester.pump();

      expect(shownBefore, isNotEmpty);
      expect(readShownTreePaths(tester), shownBefore);
    }
  });
}
