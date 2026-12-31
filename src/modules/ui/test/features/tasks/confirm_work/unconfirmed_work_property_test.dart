import 'dart:math';

import 'package:agent_orchestration/features/tasks/confirm_work/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/page_ui_steps.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_unconfirmed_items.dart';

const int _iterations = 6;
const int _mostItems = 5;
const String _refusal = 'It changed after it was shown.';

Future<void> _pumpApprovals(
  WidgetTester tester,
  FakeUnconfirmedWorkRepository repository,
) async {
  final AppDependencies dependencies = replaceRepositories(
    buildGalleryDependencies(),
    unconfirmedWorkRepository: repository,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.approvals),
    dependencies: dependencies,
  );
}

Future<void> _openItem(WidgetTester tester, UnconfirmedItem item) async {
  await pressOn(tester, find.text(item.name));
}

void main() {
  testWidgets('test_unconfirmed_work_property_lists_every_item_by_its_state', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(720101);
    for (int i = 0; i < _iterations; i += 1) {
      final List<UnconfirmedItem> items = randomUnconfirmedItems(
        random,
        count: random.nextInt(_mostItems + 1),
      );

      await _pumpApprovals(tester, FakeUnconfirmedWorkRepository(items));

      for (final UnconfirmedItem item in items) {
        expect(find.text(item.name), findsOneWidget);
      }
      final Iterable<UnconfirmedItem> finished = items.where(
        (UnconfirmedItem item) => item.isFinished,
      );
      expect(
        find.text(finishedSectionTitle),
        finished.isEmpty ? findsNothing : findsOneWidget,
      );
      expect(
        find.text(unconfirmedSectionTitle),
        finished.length == items.length ? findsNothing : findsOneWidget,
      );
    }
  });

  testWidgets(
    'test_confirm_item_property_shows_every_fact_before_confirming',
    (WidgetTester tester) async {
      final Random random = seededRandom(720102);
      for (int i = 0; i < _iterations; i += 1) {
        final List<UnconfirmedItem> items = randomUnconfirmedItems(
          random,
          count: 1 + random.nextInt(_mostItems),
        );
        final UnconfirmedItem opened = pickOne(random, items);
        final bool isConfirmed = random.nextBool();
        final FakeUnconfirmedWorkRepository repository =
            FakeUnconfirmedWorkRepository(items);
        await _pumpApprovals(tester, repository);

        await _openItem(tester, opened);

        expect(repository.confirmedFingerprints, isEmpty);
        for (final UnconfirmedFact fact in opened.facts) {
          expect(
            find.textContaining('${fact.label}: ${fact.text}'),
            findsOneWidget,
          );
        }

        await pressOn(
          tester,
          findPressable(isConfirmed ? confirmItemLabel : cancelConfirmLabel),
        );

        expect(repository.confirmedFingerprints, <String>[
          if (isConfirmed) opened.fingerprint,
        ]);
        expect(
          find.text(opened.name),
          isConfirmed ? findsNothing : findsOneWidget,
        );
      }
    },
  );

  testWidgets('test_confirm_item_property_a_refusal_is_told_and_keeps_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(720103);
    final UnconfirmedItem item = randomUnconfirmedItem(random, 1);
    final FakeUnconfirmedWorkRepository repository =
        FakeUnconfirmedWorkRepository(<UnconfirmedItem>[item])
          ..refusal = PeopleFacingRefusal(_refusal);
    await _pumpApprovals(tester, repository);

    await _openItem(tester, item);
    await pressOn(tester, findPressable(confirmItemLabel));

    expect(find.textContaining(_refusal), findsOneWidget);
    expect(repository.listUnconfirmed(), <UnconfirmedItem>[item]);
  });
}
