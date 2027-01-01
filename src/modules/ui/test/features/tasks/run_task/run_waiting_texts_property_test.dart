import 'dart:math';

import 'package:agent_orchestration/features/projects/push_changes/not_pushed_banner.dart';
import 'package:agent_orchestration/features/tasks/run_task/no_place_state.dart';
import 'package:agent_orchestration/shared/chat/message_box_note.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../shared/bridge/support/node_json_primitives.dart';
import '../../../shared/bridge/support/random_moments.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/random_page_windows.dart';

const String _sandboxDetail =
    "This task's agents run in the sandbox. It starts by itself once an "
    'online runner offers it.';
const String _localDetail =
    "This task's agents run on the runner's computer. It starts by itself "
    'once an online runner offers it.';
const Map<AgentPlace, List<String>> _designedPlaceTexts =
    <AgentPlace, List<String>>{
      AgentPlace.container: <String>[
        'No runner offers the sandbox right now',
        _sandboxDetail,
      ],
      AgentPlace.localProcess: <String>[
        'No runner runs agents on its own computer right now',
        _localDetail,
      ],
    };

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

DeviceId _randomRunner(Random random) {
  if (random.nextInt(3) == 0) {
    return DeviceId(randomUuidText(random));
  }
  return pickOne(random, galleryDevices).id;
}

List<KeptBranch> _randomKeptBranches(Random random) {
  final int count = 1 + random.nextInt(4);
  return <KeptBranch>[
    for (int index = 0; index < count; index += 1)
      KeptBranch(
        repositoryAddress: 'github.com/acme/repo-$index',
        branch: 'task/${randomHostileText(random)}',
        runner: _randomRunner(random),
      ),
  ];
}

Future<void> _pumpInPage(
  WidgetTester tester,
  Random random,
  Widget banner,
) async {
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: SingleChildScrollView(child: banner),
  );
}

String _readSentence(MixedText text) {
  final StringBuffer sentence = StringBuffer();
  for (final TextSegment segment in text.segments) {
    sentence.write(segment.text);
  }
  return sentence.toString();
}

void main() {
  testWidgets('test_no_place_state_build_property_follows_the_design', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1140901);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgentPlace place = pickOne(random, AgentPlace.values);

      await _pumpInPage(
        tester,
        random,
        NoPlaceState(place: place, onOpenDevices: null),
      );

      expect(tester.takeException(), isNull);
      expect(find.text(_designedPlaceTexts[place]![0]), findsOneWidget);
      expect(find.text(_designedPlaceTexts[place]![1]), findsOneWidget);
    }
  });

  testWidgets('test_no_place_state_build_property_places_read_apart', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1140903);

    for (final AgentPlace place in AgentPlace.values) {
      await _pumpInPage(
        tester,
        random,
        NoPlaceState(place: place, onOpenDevices: null),
      );

      for (final AgentPlace other in AgentPlace.values) {
        if (other == place) {
          continue;
        }
        expect(find.text(_designedPlaceTexts[other]![0]), findsNothing);
      }
    }
  });

  testWidgets('test_not_pushed_banner_build_property_any_runner_reads_'
      'safely', (WidgetTester tester) async {
    final Random random = seededRandom(1140904);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<KeptBranch> keptBranches = _randomKeptBranches(random);

      await _pumpInPage(
        tester,
        random,
        NotPushedBanner(keptBranches: keptBranches, deviceNames: _deviceNames),
      );

      expect(tester.takeException(), isNull);
      final List<MixedText> sentences = tester
          .widgetList<MixedText>(find.byType(MixedText))
          .toList();
      expect(sentences.length, keptBranches.length);
      for (int index = 0; index < keptBranches.length; index += 1) {
        final DeviceId runner = keptBranches[index].runner;
        final String runnerName =
            _deviceNames.findName(runner) ?? shortenIdentifier(runner.value);
        expect(_readSentence(sentences[index]), endsWith(' on $runnerName.'));
      }
    }
  });

  testWidgets('test_not_pushed_banner_build_property_fits_long_branches', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1140907);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Device runner = pickOne(random, galleryDevices);
      final KeptBranch kept = KeptBranch(
        repositoryAddress: 'github.com/acme/${'very-long-name-' * 20}',
        branch: 'task/${'rename-the-billing-module-' * 12}',
        runner: runner.id,
      );

      await _pumpInPage(
        tester,
        random,
        NotPushedBanner(
          keptBranches: <KeptBranch>[kept],
          deviceNames: _deviceNames,
        ),
      );

      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_no_place_state_build_property_devices_need_a_callback', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1140908);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool canOpen = random.nextBool();
      int openedCount = 0;
      await _pumpInPage(
        tester,
        random,
        NoPlaceState(
          place: pickOne(random, AgentPlace.values),
          onOpenDevices: canOpen ? () => openedCount += 1 : null,
        ),
      );

      final Finder button = find.text(openDevicesLabel);
      expect(button, canOpen ? findsOneWidget : findsNothing);
      if (canOpen) {
        await tester.ensureVisible(button);
        await tester.tap(button);
        expect(openedCount, 1);
      }
    }
  });

  testWidgets('test_lost_link_note_build_property_names_the_moment', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1140909);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DateTime lostAt = randomPreciseMoment(random);
      await _pumpInPage(
        tester,
        random,
        MessageBoxNote(
          icon: AppIconKind.retry,
          text: describeLostLink(lostAt),
        ),
      );

      final String moment = 'link at ${formatClockTime(lostAt)}.';
      expect(find.textContaining(moment), findsOneWidget);
      expect(tester.takeException(), isNull);
    }
  });
}
