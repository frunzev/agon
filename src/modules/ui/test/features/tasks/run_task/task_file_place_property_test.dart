import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/task_file_place.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/random_local_folders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_repository_addresses.dart';
import '../../../support/rules/local_folder_rendering.dart';

const int _largestRepositoryCount = 5;

typedef _NamedRepository = ({String folder, Repository repository});

String _randomAddress(Random random, String folder) {
  final String ending = random.nextBool() ? gitSuffix : '';
  if (random.nextBool()) {
    final String host = randomRepositoryHost(random);
    final String owner = randomPathPartWithoutGitSuffix(random);
    return '$host/$owner/$folder$ending';
  }
  return renderLocalFolderAddress(
    deviceId: DeviceId(randomDeviceIdText(random)),
    path: '${randomNormalFolderPath(random)}/$folder$ending',
  );
}

_NamedRepository _randomRepository(Random random, String folder) {
  final Repository repository = Repository(
    address: _randomAddress(random, folder),
    defaultBranch: 'main',
    agentAccess: pickOne(random, AgentAccess.values),
  );
  return (folder: folder, repository: repository);
}

List<_NamedRepository> _randomRepositories(Random random) {
  final int count = 1 + random.nextInt(_largestRepositoryCount);
  return <_NamedRepository>[
    for (int i = 0; i < count; i += 1)
      _randomRepository(random, '${randomRepositoryName(random)}_$i'),
  ];
}

void main() {
  test('test_locate_task_file_property_finds_the_named_repository', () {
    final Random random = seededRandom(88041);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<_NamedRepository> named = _randomRepositories(random);
      final _NamedRepository wanted = pickOne(random, named);
      final String path = 'lib/${randomText(random)}';

      final RepositoryFilePlace? place = locateTaskFile(
        taskPath: '${wanted.folder}/$path',
        repositories: <Repository>[
          for (final _NamedRepository entry in named) entry.repository,
          _randomRepository(random, wanted.folder).repository,
        ],
      );

      expect(place, (
        repositoryAddress: wanted.repository.address,
        path: path,
      ));
    }
  });

  test('test_locate_task_file_property_an_unknown_folder_has_no_place', () {
    final Random random = seededRandom(88042);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<_NamedRepository> named = _randomRepositories(random);
      final String unknownFolder = '${randomRepositoryName(random)}_none';

      final RepositoryFilePlace? place = locateTaskFile(
        taskPath: '$unknownFolder/${randomText(random)}',
        repositories: <Repository>[
          for (final _NamedRepository entry in named) entry.repository,
        ],
      );

      expect(place, isNull);
    }
  });
}
