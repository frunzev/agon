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
  );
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
