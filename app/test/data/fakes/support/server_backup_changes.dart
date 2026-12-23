import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/app_server_group.dart';

import '../../../support/random_inputs.dart';
import 'workspace_inputs.dart';

typedef ServerBackupStop = ({AppServerGroup before, AppServerGroup after});

typedef ServerBackupStart = ({
  FakeWorkspaceRepository repository,
  AppServerGroup before,
  AppServerGroup after,
});

Future<List<ServerBackupStart>> startRandomServerBackups(int seed) async {
  final Random random = seededRandom(seed);
  final List<ServerBackupStart> starts = <ServerBackupStart>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final AppServerGroup group = randomAppServerGroup(random);
    if (predictStartBackupProblem(group) == null) {
      final FakeWorkspaceRepository repository = buildGroupWorkspaceRepository(
        group,
      );
      final AppServerGroup started = await repository.startServerBackup();
      starts.add((repository: repository, before: group, after: started));
    }
  }
  return starts;
}

Future<List<ServerBackupStop>> stopRandomServerBackups(int seed) async {
  final Random random = seededRandom(seed);
  final List<ServerBackupStop> stops = <ServerBackupStop>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final AppServerGroup group = randomAppServerGroup(random);
    if (predictStopBackupProblem(group) == null) {
      final AppServerGroup stopped = await buildGroupWorkspaceRepository(group)
          .stopServerBackup();
      stops.add((before: group, after: stopped));
    }
  }
  return stops;
}
