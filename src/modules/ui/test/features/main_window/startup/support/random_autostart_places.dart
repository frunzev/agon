import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/xdg_autostart.dart';
import 'package:agent_orchestration/features/main_window/startup/xdg_autostart_login_item.dart';

import '../../../../shared/background/support/autostart_expectations.dart';
import '../../../../shared/background/support/autostart_folders.dart';
import '../../../../shared/background/support/hostile_paths.dart';
import '../../../../support/random_inputs.dart';

typedef AutostartPlace = ({
  Directory root,
  Map<String, String> environment,
  String entryPath,
});

AutostartPlace randomAutostartPlace(Random random) {
  final Directory root = createTemporaryFolder();
  final Map<String, String> environment = randomEnvironmentInside(
    random,
    root,
  );
  return (
    root: root,
    environment: environment,
    entryPath: locateAutostartEntry(environment),
  );
}

String pickFolderAboveEntry(Random random, AutostartPlace place) {
  final List<String> folders = listFoldersBetween(
    root: place.root,
    entryPath: place.entryPath,
  );
  return pickOne(random, folders);
}

XdgAutostartLoginItem buildRandomLoginItem(
  Random random,
  AutostartPlace place,
) {
  return XdgAutostartLoginItem(
    environment: place.environment,
    executablePath: randomHostileAbsolutePath(random),
  );
}
