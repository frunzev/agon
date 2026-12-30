import 'dart:math';

import 'package:agent_orchestration/features/projects/push_changes/kept_branch_text.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_repository_addresses.dart';

typedef _RandomRepository = ({String address, String host, String path});

_RandomRepository _randomRepository(Random random) {
  final String host = randomRepositoryHost(random);
  final String path =
      '${randomRepositoryName(random)}/${randomRepositoryName(random)}';
  return (address: '$host/$path', host: host, path: path);
}

KeptBranch _randomKeptBranch(Random random, String repositoryAddress) {
  return KeptBranch(
    repositoryAddress: repositoryAddress,
    branch: randomHostileText(random),
    runner: pickOne(random, galleryDevices).id,
  );
}

void main() {
  final DeviceNames deviceNames = DeviceNames(galleryDevices);

  test('test_describe_kept_branch_property_follows_the_design_sentence', () {
    final Random random = seededRandom(930301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RandomRepository repository = _randomRepository(random);
      final Device runner = pickOne(random, galleryDevices);
      final KeptBranch kept = KeptBranch(
        repositoryAddress: repository.address,
        branch: randomHostileText(random),
        runner: runner.id,
      );

      final String sentence = joinSegmentTexts(
        describeKeptBranch(kept: kept, deviceNames: deviceNames),
      );

      expect(
        sentence,
        'The commits of ${repository.path} stay on '
        '${kept.branch} on ${runner.name}.',
      );
    }
  });

  test('test_describe_kept_branch_property_only_the_branch_is_monospace', () {
    final Random random = seededRandom(930302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final KeptBranch kept = _randomKeptBranch(
        random,
        _randomRepository(random).address,
      );

      final List<TextSegment> segments = describeKeptBranch(
        kept: kept,
        deviceNames: deviceNames,
      );

      final List<TextSegment> monospaced = <TextSegment>[
        for (final TextSegment segment in segments)
          if (segment.face == TextFace.monospace) segment,
      ];
      expect(monospaced.length, 1);
      expect(monospaced.single.text, kept.branch);
    }
  });

  test('test_describe_kept_branch_property_hides_host_and_device_id', () {
    final Random random = seededRandom(930303);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RandomRepository repository = _randomRepository(random);
      final KeptBranch kept = KeptBranch(
        repositoryAddress: repository.address,
        branch: 'task/ship',
        runner: pickOne(random, galleryDevices).id,
      );

      final String sentence = joinSegmentTexts(
        describeKeptBranch(kept: kept, deviceNames: deviceNames),
      );

      expect(sentence, isNot(contains('${repository.host}/')));
      expect(sentence, isNot(contains(kept.runner.value)));
    }
  });
}
