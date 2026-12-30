import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';

import '../../../../support/random_inputs.dart';
import '../../../../support/random_repository_addresses.dart';

const List<String> _branchNames = <String>['main', 'develop', 'release/2.4'];
const int _largestRepositoryCount = 4;
const int _largestSuffixRepeat = 3;

String randomCanonicalAddress(Random random) {
  final String host = randomRepositoryHost(random);
  final String owner = randomPathPartWithoutGitSuffix(random);
  final String name = randomPathPartWithoutGitSuffix(random);
  return '$host/$owner/$name';
}

String spellAddressDifferently(Random random, String canonical) {
  final List<String> parts = canonical.split('/');
  final String host = scrambleLetterCase(random, parts[0]);
  final String path = '${parts[1]}/${parts[2]}';
  final String suffix = gitSuffix * random.nextInt(_largestSuffixRepeat);
  final String slashes = '/' * random.nextInt(_largestSuffixRepeat);
  final String spelled = pickOne(random, <String>[
    '$host/$path',
    'https://$host/$path',
    'HTTPS://$host/$path',
    'git@$host:$path',
  ]);
  final String padding = ' ' * random.nextInt(_largestSuffixRepeat);
  return '$padding$spelled$suffix$slashes$padding';
}

Repository randomRepositoryAt(Random random, String address) {
  return Repository(
    address: address,
    defaultBranch: pickOne(random, _branchNames),
    agentAccess: pickOne(random, AgentAccess.values),
  );
}

List<Repository> randomDistinctRepositories(Random random) {
  final int count = random.nextInt(_largestRepositoryCount);
  final List<String> addresses = <String>[];
  while (addresses.length < count) {
    final String address = randomCanonicalAddress(random);
    if (!addresses.contains(address)) {
      addresses.add(address);
    }
  }
  return <Repository>[
    for (final String address in addresses)
      randomRepositoryAt(random, address),
  ];
}

String describeRepository(Repository repository) {
  return '${repository.address}|${repository.defaultBranch}|'
      '${repository.agentAccess.name}';
}

List<String> listAddresses(Project project) {
  return <String>[
    for (final Repository repository in project.repositories)
      repository.address,
  ];
}
