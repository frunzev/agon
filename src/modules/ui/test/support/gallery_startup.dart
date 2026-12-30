import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

import 'fakes.dart';

NodeStartup buildGalleryStartup() {
  return NodeStartup(
    startApp: startGallery,
    startAppAsNewDevice: startGallery,
    startAppOnOldCopy: startGallery,
    startAppSettingDataAside: startGallery,
    startAppOnRunningNode: startGallery,
    findOldCopy: findNoOldCopy,
    openNetworkReach: openGalleryNetworkReach,
  );
}

NetworkReachRepository openGalleryNetworkReach() {
  return FakeNetworkReachRepository(savedReach: NetworkReach.sameNetworkOnly);
}

Future<OldCopyFinding> findNoOldCopy() async {
  return const OldCopyFinding(isServerBack: false, oldCopy: null);
}

Future<StartedApp> startGallery() async {
  return StartedApp(
    dependencies: buildGalleryDependencies(),
    navigation: AppNavigation(
      initialRoute: const SectionRoute(AppSection.tasks),
    ),
    runningNode: null,
  );
}
