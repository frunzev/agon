import 'dart:async';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';

import '../../../../support/fakes.dart';

final class PendingAppStarts {
  final List<Completer<StartedApp>> appStarts = <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> newDeviceStarts =
      <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> oldCopyStarts = <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> runningNodeStarts =
      <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> settingDataAsideStarts =
      <Completer<StartedApp>>[];
  final List<Completer<StartedApp>> everyStartInOrder =
      <Completer<StartedApp>>[];
  final List<Completer<OldCopyFinding>> oldCopySearches =
      <Completer<OldCopyFinding>>[];

  final FakeNetworkReachRepository networkReach = FakeNetworkReachRepository(
    savedReach: NetworkReach.sameNetworkOnly,
  );

  NodeStartup buildStartup() {
    return NodeStartup(
      startApp: _startApp,
      startAppAsNewDevice: _startAppAsNewDevice,
      startAppOnOldCopy: _startAppOnOldCopy,
      startAppSettingDataAside: _startAppSettingDataAside,
      startAppOnRunningNode: _startAppOnRunningNode,
      findOldCopy: _findOldCopy,
      openNetworkReach: () => networkReach,
    );
  }

  Future<StartedApp> _startApp() => _record(appStarts);

  Future<StartedApp> _startAppAsNewDevice() => _record(newDeviceStarts);

  Future<StartedApp> _startAppOnOldCopy() => _record(oldCopyStarts);

  Future<StartedApp> _startAppSettingDataAside() {
    return _record(settingDataAsideStarts);
  }

  Future<StartedApp> _startAppOnRunningNode() => _record(runningNodeStarts);

  Future<OldCopyFinding> _findOldCopy() {
    final Completer<OldCopyFinding> search = Completer<OldCopyFinding>();
    oldCopySearches.add(search);
    return search.future;
  }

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
