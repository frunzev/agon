import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_files.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/screens/files/repository_file_screen.dart';
import 'package:agent_orchestration/screens/task_run/task_run_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/recording_native_windows.dart';
import '../support/run_window_harness.dart';

const ProjectFilesRoute _filesRoute = ProjectFilesRoute(
  projectId: GalleryProjectIds.acmeApp,
  repositoryAddress: galleryAppRepositoryAddress,
);

void main() {
  testWidgets('test_run_window_screen_property_shows_the_opened_file', (
    WidgetTester tester,
  ) async {
    final FilesFromRunner source =
        galleryFileSources[galleryAppRepositoryAddress]! as FilesFromRunner;
    final AppNavigation navigation = await pumpRunWindow(
      tester,
      runId: GalleryRunIds.release42,
      dependencies: buildGalleryDependencies(),
      onTopSwitch: RecordingOnTopSwitch(),
    );
    final List<String> textPaths = <String>[
      for (final FakeRepositoryFile file in galleryRepositoryFiles)
        if (file.repositoryAddress == galleryAppRepositoryAddress &&
            file.preview is TextFilePreview)
          file.path,
    ];

    for (final String path in textPaths) {
      final RepositoryFileRoute fileRoute = RepositoryFileRoute(
        filesRoute: _filesRoute,
        source: source,
        branch: source.branches.first,
        path: path,
      );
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
}
