import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_groups.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirements_source.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/gherkin/requirement_files.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../browse_files/files_screen_repositories.dart';
import 'support/random_requirements.dart';
import 'support/requirements_board_rig.dart';

const String _address = 'github.com/acme/app';
const String _defaultBranch = 'main';
const String _sameScenario = 'Scenario: The same everywhere';
const int _nameSpan = 4;
const int _mostPaths = 12;
const List<String> _modules = <String>['tasks', 'agents', 'ui'];
const List<String> _otherBranches = <String>['release', 'next', 'old'];

Future<RequirementsLoad> _load(ScreenFileRepository files) {
  return loadRequirements(
    fileRepository: files,
    projectId: boardProjectId,
    repository: buildBoardProject(const <String>[_address])
        .repositories
        .single,
  );
}

bool _isOnlyNamesake(String path, List<String> paths) {
  final Iterable<String> namesakes = paths.where(
    (String other) => readFileName(other) == readFileName(path),
  );
  return namesakes.length == 1;
}

String _describeScenario(RequirementScenario scenario) {
  return '${scenario.path} ${scenario.name}';
}

String _randomPath(Random random) {
  final String name = 'feature${random.nextInt(_nameSpan)}';
  final String module = pickOne(random, _modules);
  return pickOne(random, <String>[
    'requirements/$name.feature',
    'requirements/old/$name.feature',
    'src/$name.feature',
    'src/features/$name/$name.feature',
    'src/modules/$name.feature',
    'src/modules/$module/$name.feature',
    'src/modules/$module/shared/$name/$name.feature',
    'src/modules/$module/features/$name.feature',
    'src/modules/$module/features/$name/$name.feature',
    'src/modules/$module/features/$name/tests/$name.feature',
    'src/modules/$module/features/other/$name.feature',
    'other/src/modules/$module/features/$name/$name.feature',
  ]);
}

List<String> _findInFolder(Set<String> paths) {
  final Directory repository = Directory.systemTemp.createTempSync(
    'shown_requirements_',
  );
  addTearDown(() => repository.deleteSync(recursive: true));
  for (final String path in paths) {
    File('${repository.path}/$path')
      ..parent.createSync(recursive: true)
      ..writeAsStringSync('');
  }
  return findRequirementFiles(repository.path);
}

ScreenFileRepository _buildFiles({
  required Map<String, RepositoryFileSource> sources,
  required List<FakeRepositoryFile> files,
}) {
  return ScreenFileRepository(
    FakeFileRepository(sources: sources, files: files),
  );
}

List<String> _randomBranches(Random random) {
  final List<String> branches = <String>[
    pickOne(random, _otherBranches),
    if (random.nextBool()) _defaultBranch,
  ];
  branches.shuffle(random);
  return branches;
}

void main() {
  test('test_load_requirements_property_reads_every_feature_file', () async {
    final Random random = seededRandom(731201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RequirementSample> samples = randomRequirementSamples(random);
      final List<String> branches = _randomBranches(random);
      final ScreenFileRepository files = _buildFiles(
        sources: <String, RepositoryFileSource>{
          _address: buildRunnerSource(branches),
        },
        files: writeRequirementFiles(address: _address, samples: samples),
      );

      final RequirementsLoad load = await _load(files);

      expect(load, isA<LoadedRequirements>());
      final LoadedRequirements loaded = load as LoadedRequirements;
      expect(loaded.repositoryAddress, _address);
      expect(loaded.features, listFeatures(samples));
      expect(
        loaded.scenarios.map(_describeScenario),
        samples.map(
          (RequirementSample sample) => _describeScenario(sample.scenario),
        ),
      );
      for (final RequirementSample sample in samples) {
        final AgentFindings findings = findAgentFindings(
          loaded.findings,
          sample.scenario,
        );
        expect(findings.checks, sample.findings.checks);
        expect(findings.tests, sample.findings.tests);
      }
      final String branch = branches.contains(_defaultBranch)
          ? _defaultBranch
          : branches.first;
      for (final RepositoryBranchLocation location in files.askedLocations) {
        expect(location.branch, branch);
      }
      expect(files.listedFolders.toSet().length, files.listedFolders.length);
      expect(loaded.features.clear, throwsUnsupportedError);
      expect(loaded.scenarios.clear, throwsUnsupportedError);
    }
  });

  test(
    'test_load_requirements_property_finds_what_the_test_reader_finds',
    () async {
      final Random random = seededRandom(731205);

      for (int i = 0; i < propertyIterations; i += 1) {
        final Set<String> paths = <String>{
          'requirements/first.feature',
          'src/modules/ui/first.feature',
          for (int k = random.nextInt(_mostPaths); k > 0; k -= 1)
            _randomPath(random),
        };
        final ScreenFileRepository files = _buildFiles(
          sources: <String, RepositoryFileSource>{
            _address: buildRunnerSource(<String>[_defaultBranch]),
          },
          files: <FakeRepositoryFile>[
            for (final String path in paths)
              textFile(address: _address, path: path, text: _sameScenario),
          ],
        );

        final RequirementsLoad load = await _load(files);

        final LoadedRequirements loaded = load as LoadedRequirements;
        final List<String> expected = _findInFolder(paths);
        expect(
          loaded.scenarios.map((RequirementScenario shown) => shown.path),
          unorderedEquals(expected),
        );
        expect(files.readPaths, unorderedEquals(expected));
        final Set<RequirementKey> keys = <RequirementKey>{
          for (final RequirementScenario shown in loaded.scenarios)
            keyForScenario(_address, shown),
        };
        expect(keys, hasLength(expected.length));
        expect(
          loaded.features,
          unorderedEquals(<String>[
            for (final String path in expected)
              if (_isOnlyNamesake(path, expected))
                readFileName(path)
              else
                path,
          ]),
        );
      }
    },
  );

  test('test_load_requirements_property_no_runner_reads_no_file', () async {
    final Random random = seededRandom(731202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScreenFileRepository files = _buildFiles(
        sources: const <String, RepositoryFileSource>{},
        files: writeRequirementFiles(
          address: _address,
          samples: randomRequirementSamples(random),
        ),
      );

      final RequirementsLoad load = await _load(files);

      expect(load, isA<RequirementsWithoutRunner>());
      expect(files.askedOperations, <FileOperation>[FileOperation.open]);
    }
  });

  test('test_load_requirements_property_unreadable_repos_explain', () async {
    final Random random = seededRandom(731203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool hasBranch = random.nextBool();
      final ScreenFileRepository files = _buildFiles(
        sources: <String, RepositoryFileSource>{
          _address: buildRunnerSource(<String>[if (hasBranch) _defaultBranch]),
        },
        files: <FakeRepositoryFile>[
          FakeRepositoryFile(
            repositoryAddress: _address,
            path: pickOne(random, <String>[
              metadataPath,
              'requirements/large.feature',
            ]),
            size: random.nextInt(1000),
            preview: UnavailableFilePreview(
              pickOne(random, PreviewUnavailableReason.values),
            ),
          ),
        ],
      );

      await expectLater(_load(files), throwsA(isA<PeopleFacingRefusal>()));
      expect(files.askedOperations.length, hasBranch ? 4 : 1);
    }
  });

  test(
    'test_load_requirements_property_no_folder_is_no_requirement',
    () async {
      final Random random = seededRandom(731204);
      const List<String> otherPaths = <String>[
        'README.md',
        'requirements',
        'requirements.txt',
        'docs/requirements/login.feature',
      ];

      for (int i = 0; i < propertyIterations; i += 1) {
        final ScreenFileRepository files = _buildFiles(
          sources: <String, RepositoryFileSource>{
            _address: buildRunnerSource(_randomBranches(random)),
          },
          files: <FakeRepositoryFile>[
            for (final String path in otherPaths)
              if (random.nextBool())
                FakeRepositoryFile(
                  repositoryAddress: _address,
                  path: path,
                  size: random.nextInt(1000),
                  preview: const TextFilePreview('Scenario: not one'),
                ),
          ],
        );

        final RequirementsLoad load = await _load(files);

        expect((load as LoadedRequirements).scenarios, isEmpty);
        expect(load.features, isEmpty);
      }
    },
  );
}
