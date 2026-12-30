import 'package:agent_orchestration/features/main_window/menu/route_screens.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_files.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_pairing.dart';

const ProjectFilesRoute _galleryFilesRoute = ProjectFilesRoute(
  projectId: GalleryProjectIds.acmeApp,
  repositoryAddress: galleryAppRepositoryAddress,
);

void main() {
  final AppDependencies dependencies = buildGalleryDependencies();
  final AppNavigation navigation = AppNavigation(
    initialRoute: const SectionRoute(AppSection.tasks),
  );

  test('test_build_route_screen_property_every_route_has_a_screen', () {
    final List<AppRoute> routes = <AppRoute>[
      for (final AppSection section in AppSection.values)
        SectionRoute(section),
      const AgonWorkRoute(AppSection.workflows),
      const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
      const TaskRunRoute(GalleryRunIds.release42),
      const TaskRunRoute(GalleryRunIds.release42),
      const JobDetailRoute(GalleryTaskIds.updateDependencies),
      const WorkflowChangeRoute(GalleryWorkflowIds.trainRanker),
      const WorkspaceSwitcherRoute(),
      const SkillDetailRoute(GallerySkillIds.iosRelease),
      const RuleDetailRoute(RuleId('rule-never-push-to-main')),
      const RunnerDetailRoute(GalleryDeviceIds.gpuBox),
      const RunnerTerminalRoute(GalleryDeviceIds.gpuBox),
      const PairingCodeRoute(),
      const PairingApprovalRoute(),
      const SetupRoleRoute(),
      const PairingCodeEntryRoute(DeviceRole.runner),
      const PairingCodeEntryRoute(DeviceRole.client),
      PairingDoneRoute(galleryPairingOutcome),
      const ProjectRoute(GalleryProjectIds.acmeApp),
      _galleryFilesRoute,
      RepositoryFileRoute(
        filesRoute: _galleryFilesRoute,
        source:
            galleryFileSources[galleryAppRepositoryAddress]!
                as FilesFromRunner,
        branch: 'main',
        path: 'README.md',
      ),
      const WorkflowDetailRoute(GalleryWorkflowIds.release),
    ];

    for (final AppRoute route in routes) {
      expect(
        buildRouteScreen(
          route: route,
          dependencies: dependencies,
          navigation: navigation,
          runWindowOpener: null,
        ),
        isA<Widget>(),
      );
    }
  });
}
