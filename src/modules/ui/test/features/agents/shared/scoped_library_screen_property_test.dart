import 'dart:math';

import 'package:agent_orchestration/features/agents/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fake_task_work_links.dart';
import '../../../support/fakes.dart';
import '../../../support/fixed_clock.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_scope_catalogs.dart';
import '../../../support/widget_harness.dart';

const int _mostWatchedRepositories = 4;
const int _mostChanges = 6;

final class _CatalogRecordingScreen extends ScopedLibraryScreen {
  const _CatalogRecordingScreen({
    required this.watchedNotifiers,
    required this.shownCatalogs,
    required super.workspaceRepository,
    required super.projectRepository,
    required super.navigation,
  });

  final List<ValueNotifier<int>> watchedNotifiers;
  final List<ScopeCatalog> shownCatalogs;

  @override
  List<Listenable> get watchedRepositories => watchedNotifiers;

  @override
  Widget buildPage(BuildContext context, ScopeCatalog catalog) {
    shownCatalogs.add(catalog);
    return Text('${catalog.workspaces.length}');
  }
}

typedef _ScopeRepositories = ({
  FakeWorkspaceRepository workspaceRepository,
  FakeProjectRepository projectRepository,
});

_ScopeRepositories _buildScopeRepositories(ScopeCatalog catalog) {
  final FakeWorkspaceRepository workspaceRepository = FakeWorkspaceRepository(
    workspaces: catalog.workspaces,
    currentWorkspaceId: catalog.workspaces.first.id,
    appServerStatus: galleryAppServerStatus,
    appServerGroup: galleryAppServerGroup,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    clock: FixedClock(galleryNow),
  );
  final FakeProjectRepository projectRepository = FakeProjectRepository(
    projects: catalog.projects,
    taskWork: buildEmptyTaskWork(),
  );
  return (
    workspaceRepository: workspaceRepository,
    projectRepository: projectRepository,
  );
}

Future<void> _pumpScreen(
  WidgetTester tester, {
  required _ScopeRepositories repositories,
  required List<ValueNotifier<int>> watchedNotifiers,
  required List<ScopeCatalog> shownCatalogs,
}) async {
  await tester.pumpWidget(
    wrapInApp(
      _CatalogRecordingScreen(
        watchedNotifiers: watchedNotifiers,
        shownCatalogs: shownCatalogs,
        workspaceRepository: repositories.workspaceRepository,
        projectRepository: repositories.projectRepository,
        navigation: AppNavigation(
          initialRoute: const SectionRoute(AppSection.skills),
        ),
      ),
      platform: desktopPlatform,
    ),
  );
}

Set<String> _collectWorkspaceIds(List<Workspace> workspaces) {
  return <String>{
    for (final Workspace workspace in workspaces) workspace.id.value,
  };
}

Set<String> _collectProjectIds(List<Project> projects) {
  return <String>{for (final Project project in projects) project.id.value};
}

void main() {
  testWidgets('test_build_property_redraws_the_page_once_per_watched_'
      'repository_change', (WidgetTester tester) async {
    final Random random = seededRandom(1193001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int watchedCount = 1 + random.nextInt(_mostWatchedRepositories);
      final List<ValueNotifier<int>> watchedNotifiers = <ValueNotifier<int>>[
        for (int index = 0; index < watchedCount; index += 1)
          ValueNotifier<int>(0),
      ];
      final List<ScopeCatalog> shownCatalogs = <ScopeCatalog>[];
      await _pumpScreen(
        tester,
        repositories: _buildScopeRepositories(randomScopeCatalog(random)),
        watchedNotifiers: watchedNotifiers,
        shownCatalogs: shownCatalogs,
      );
      final int drawsBeforeChanges = shownCatalogs.length;
      final int changeCount = random.nextInt(_mostChanges + 1);

      for (int change = 0; change < changeCount; change += 1) {
        pickOne(random, watchedNotifiers).value += 1;
        await tester.pump();
      }

      expect(shownCatalogs.length, drawsBeforeChanges + changeCount);
    }
  });

  testWidgets('test_build_page_with_catalog_property_hands_every_workspace_'
      'and_project_and_redraws_on_a_workspace_switch', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1193002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final _ScopeRepositories repositories = _buildScopeRepositories(catalog);
      final List<ScopeCatalog> shownCatalogs = <ScopeCatalog>[];
      await _pumpScreen(
        tester,
        repositories: repositories,
        watchedNotifiers: <ValueNotifier<int>>[ValueNotifier<int>(0)],
        shownCatalogs: shownCatalogs,
      );
      final WorkspaceId switchedTo = pickOne(random, catalog.workspaces).id;

      await repositories.workspaceRepository.switchWorkspace(switchedTo);
      await tester.pump();

      expect(shownCatalogs.length, greaterThanOrEqualTo(2));
      final ScopeCatalog shown = shownCatalogs.last;
      expect(
        _collectWorkspaceIds(shown.workspaces),
        _collectWorkspaceIds(catalog.workspaces),
      );
      expect(
        _collectProjectIds(shown.projects),
        _collectProjectIds(catalog.projects),
      );
    }
  });
}
