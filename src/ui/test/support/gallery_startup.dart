import 'package:agent_orchestration/data/models/network_reach.dart';
import 'package:agent_orchestration/data/models/old_copy.dart';
import 'package:agent_orchestration/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';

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
