import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/rules/local_folder_address.dart';

import '../../support/random_inputs.dart';
import '../../support/random_repository_addresses.dart';

const DeviceId editorDeviceId = GalleryDeviceIds.airLaptop;
const List<String> _folderParents = <String>['/work', '/code/web', '/x'];

String randomCanonicalHostedAddress(Random random) {
  final String host = randomRepositoryHost(random);
  final String owner = randomPathPartWithoutGitSuffix(random);
  final String name = randomPathPartWithoutGitSuffix(random);
  return '$host/$owner/$name';
}

String randomFolderPath(Random random, int index) {
  return '${pickOne(random, _folderParents)}/f${random.nextInt(9)}-$index';
}

String renderEditorFolderAddress(String path) {
  return renderLocalFolderAddress(deviceId: editorDeviceId, path: path);
}
