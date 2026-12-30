import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';

import '../../../bridge/support/random_catalog_json.dart';

typedef MappedRepository = ({node.Repository wire, Repository repository});

MappedRepository mapRandomWireRepository(Random random) {
  final node.Repository wire = node.Repository.fromJson(
    randomRepositoryJson(random),
  );
  final Repository repository = mapRepositoryFromNode(wire);
  return (wire: wire, repository: repository);
}
