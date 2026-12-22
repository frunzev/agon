import 'dart:async';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';

final class PendingAppStarts {
  final List<Completer<StartedApp>> appStarts = <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> newDeviceStarts =
      <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> everyStartInOrder =
      <Completer<StartedApp>>[];

  NodeStartup buildStartup() {
    return NodeStartup(
      startApp: _startApp,
      startAppAsNewDevice: _startAppAsNewDevice,
    );
  }

  Future<StartedApp> _startApp() => _record(appStarts);

  Future<StartedApp> _startAppAsNewDevice() => _record(newDeviceStarts);

  Future<StartedApp> _record(List<Completer<StartedApp>> starts) {
    final Completer<StartedApp> start = Completer<StartedApp>();
    starts.add(start);
    everyStartInOrder.add(start);
    return start.future;
  }
}

StartedApp buildGalleryStartedApp(AppRoute initialRoute) {
  return StartedApp(
    dependencies: buildGalleryDependencies(),
    navigation: AppNavigation(initialRoute: initialRoute),
    runningNode: null,
  );
}
