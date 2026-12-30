import 'dart:math';

import 'package:agent_orchestration/features/projects/push_changes/kept_branch_text.dart';
import 'package:agent_orchestration/features/projects/push_changes/not_pushed_banner.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const List<DeviceId> _runners = <DeviceId>[
  GalleryDeviceIds.officeServer,
  GalleryDeviceIds.macStudio,
  GalleryDeviceIds.gpuBox,
];

KeptBranch _randomKeptBranch(Random random, String repository) {
  return KeptBranch(
    repositoryAddress: repository,
    branch: 'task/${randomWordPhrase(random).replaceAll(' ', '-')}',
    runner: pickOne(random, _runners),
  );
}

List<KeptBranch> _randomKeptBranches(Random random, int count) {
  final List<String> repositories = <String>[..._repositories]
    ..shuffle(random);
  return <KeptBranch>[
    for (final String repository in repositories.take(count))
      _randomKeptBranch(random, repository),
  ];
}

String _joinSegments(List<TextSegment> segments) {
  return <String>[for (final TextSegment segment in segments) segment.text]
      .join();
}

const List<String> _repositories = <String>[
  'github.com/acme/app',
  'github.com/acme/api',
  'gitlab.com/tools/ranker',
];

void main() {
  final DeviceNames deviceNames = DeviceNames(galleryDevices);

  test('test_describe_kept_branch_property_names_branch_runner_and_repo', () {
    final Random random = seededRandom(96);

    for (int i = 0; i < propertyIterations; i += 1) {
      final KeptBranch kept = _randomKeptBranch(
        random,
        pickOne(random, _repositories),
      );

      final List<TextSegment> segments = describeKeptBranch(
        kept: kept,
        deviceNames: deviceNames,
      );

      final String sentence = _joinSegments(segments);
      final String path = kept.repositoryAddress.split('/').skip(1).join('/');
      expect(sentence, contains('The commits of $path stay on '));
      expect(sentence, contains(deviceNames.describeDevice(kept.runner)));
      final TextSegment branch = segments.firstWhere(
        (TextSegment segment) => segment.face == TextFace.monospace,
      );
      expect(branch.text, kept.branch);
    }
  });

  testWidgets('test_not_pushed_banner_property_names_every_kept_branch', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<KeptBranch> keptBranches = _randomKeptBranches(
        random,
        1 + random.nextInt(_repositories.length),
      );
      useViewSize(tester, desktopSize);
      await tester.pumpWidget(
        wrapInApp(
          NotPushedBanner(
            keptBranches: keptBranches,
            deviceNames: deviceNames,
          ),
          platform: desktopPlatform,
        ),
      );

      expect(find.text(keptBranchesTitle), findsOneWidget);
      for (final KeptBranch kept in keptBranches) {
        final String sentence = _joinSegments(
          describeKeptBranch(kept: kept, deviceNames: deviceNames),
        );
        expect(find.text(sentence, findRichText: true), findsOneWidget);
      }
    }
  });
}
