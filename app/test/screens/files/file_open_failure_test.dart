import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../../support/app_harness.dart';
import 'counting_file_repository.dart';
import 'file_screen_steps.dart';

final class RefusingFileRepository implements FileRepository {
  const RefusingFileRepository();

  @override
  Future<RepositoryFileSource> openRepository({
    required ProjectId projectId,
    required String repositoryAddress,
    required DeviceId? preferredRunnerId,
  }) async {
    throw PeopleFacingRefusal('the runner refused to show the files');
  }

  @override
  Future<List<RepositoryEntry>> listFolder({
    required RepositoryBranchLocation location,
    required String folder,
  }) async {
    throw PeopleFacingRefusal('unused');
  }

  @override
  Future<RepositoryFile> readFile({
    required RepositoryBranchLocation location,
    required String path,
  }) async {
    throw PeopleFacingRefusal('unused');
  }
}

void main() {
  testWidgets('try again opens the repository again', (
    WidgetTester tester,
  ) async {
    final CountingFileRepository counting = CountingFileRepository(
      buildGalleryDependencies().fileRepository,
    );
    await openFiles(
      tester,
      size: phoneSize,
      route: apiFilesRoute,
      dependencies: withFileRepository(counting),
    );

    await tester.tap(find.text('Try again'));
    await pumpFrames(tester);

    expect(counting.askedPreferences.length, 2);
    expect(find.text('No runner with acme/api is online'), findsOneWidget);
  });

  testWidgets('see runners opens the runners settings', (
    WidgetTester tester,
  ) async {
    final AppNavigation navigation = await openFiles(
      tester,
      size: desktopSize,
      route: apiFilesRoute,
    );

    await tester.tap(find.text('See runners'));
    await pumpFrames(tester);

    expect(navigation.currentRoute, const SectionRoute(AppSection.devices));
  });

  testWidgets('a refused opening shows the problem', (
    WidgetTester tester,
  ) async {
    await openFiles(
      tester,
      size: phoneSize,
      route: appFilesRoute,
      dependencies: withFileRepository(const RefusingFileRepository()),
    );

    expect(find.text('the runner refused to show the files'), findsOneWidget);
    expect(find.text('Files'), findsOneWidget);
  });
}
