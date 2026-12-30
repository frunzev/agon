import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/gallery/gallery_devices.dart';
import '../../support/random_inputs.dart';
import '../bridge/support/hostile_texts.dart';

const String _anyRunner = 'Any runner';
const String _labelsLead = 'Any runner with ';

List<String> _randomLabels(Random random) {
  final int count = random.nextInt(4);
  return <String>[for (int i = 0; i < count; i += 1) 'label-$i'];
}

RunnerTarget _randomTarget(Random random) {
  return pickOne<RunnerTarget>(random, <RunnerTarget>[
    const AnyFreeRunner(),
    SpecificRunner(pickOne(random, galleryDevices).id),
    RunnerWithLabels(_randomLabels(random)),
    RunnerWithLabels(<String>[
      for (final String text in randomHostileTexts(random)) 'gpu$text',
    ]),
  ]);
}

void main() {
  final DeviceNames deviceNames = DeviceNames(galleryDevices);

  test('test_describe_runner_target_property_specific_shows_only_name', () {
    final Random random = seededRandom(930801);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = pickOne(random, galleryDevices);

      final List<TextSegment> segments = describeRunnerTarget(
        SpecificRunner(device.id),
        deviceNames,
      );

      expect(segments.length, 1);
      expect(segments.single.text, device.name);
      expect(segments.single.face, TextFace.monospace);
      expect(joinSegmentTexts(segments), isNot(contains(device.id.value)));
    }
  });

  test('test_describe_runner_target_property_labels_listed_in_order', () {
    final Random random = seededRandom(930802);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> labels = <String>[
        'label-first',
        ..._randomLabels(random),
      ];

      final List<TextSegment> segments = describeRunnerTarget(
        RunnerWithLabels(labels),
        deviceNames,
      );

      expect(segments.first.text, _labelsLead);
      expect(segments.first.face, TextFace.body);
      expect(segments.last.text, labels.join(', '));
      expect(segments.last.face, TextFace.monospace);
    }
  });

  test('test_describe_runner_target_property_never_dangles_or_empties', () {
    final Random random = seededRandom(930803);
    for (int i = 0; i < propertyIterations; i += 1) {
      final RunnerTarget target = _randomTarget(random);

      final List<TextSegment> segments = describeRunnerTarget(
        target,
        deviceNames,
      );

      expect(joinSegmentTexts(segments), isNot(endsWith('with ')));
      expect(joinSegmentTexts(segments).trim(), isNotEmpty);
      for (final TextSegment segment in segments) {
        expect(segment.text, isNotEmpty);
      }
    }
  });

  test('test_describe_runner_target_property_empty_labels_mean_any', () {
    final List<TextSegment> segments = describeRunnerTarget(
      RunnerWithLabels(const <String>[]),
      deviceNames,
    );

    expect(joinSegmentTexts(segments), _anyRunner);
    expect(
      joinSegmentTexts(
        describeRunnerTarget(const AnyFreeRunner(), deviceNames),
      ),
      _anyRunner,
    );
  });

  test('test_describe_runner_target_text_property_reads_like_its_'
      'segments', () {
    final Random random = seededRandom(930805);
    for (int i = 0; i < propertyIterations; i += 1) {
      final RunnerTarget target = _randomTarget(random);

      expect(
        describeRunnerTargetText(target, deviceNames),
        joinSegmentTexts(describeRunnerTarget(target, deviceNames)),
      );
    }
  });
}
