import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/background/xdg_autostart.dart';
import 'package:agent_orchestration/background/xdg_autostart_login_item.dart';

import '../../support/random_inputs.dart';
import 'autostart_expectations.dart';
import 'autostart_folders.dart';
import 'hostile_paths.dart';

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
