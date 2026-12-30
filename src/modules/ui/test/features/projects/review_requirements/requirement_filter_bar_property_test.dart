import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_filter_bar.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/features/projects/review_requirements/search_field.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const double _gap = 8;
const double _widestSearch = 352;
const double _widestPhone = 480;
const double _tolerance = 0.01;
const int _longestNameLength = 40;
const Key _repositoryKey = ValueKey<String>('repository');

Widget _buildRepositoryChoice(String repository) {
  return SelectField<String?>.filter(
    key: _repositoryKey,
    value: repository,
    entries: <SelectEntry<String?>>[
      SelectOption<String?>(value: repository, label: repository),
    ],
    onChanged: (String? _) {},
  );
}

Future<double> _pumpBar(
  WidgetTester tester,
  Random random, {
  required double widest,
  required Widget? repositoryChoice,
}) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widest,
  );
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: RequirementFilterBar(
      repositoryChoice: repositoryChoice,
      features: const <String>['login.feature'],
      filters: const RequirementFilters(),
      onChanged: (RequirementFilters _) {},
    ),
  );
  expect(tester.takeException(), isNull, reason: 'width $width');
  return width;
}

void main() {
  testWidgets('test_requirement_filter_bar_property_search_and_repo_share_'
      'one_row', (WidgetTester tester) async {
    final Random random = seededRandom(731101);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final String repository =
          'acme/${'a' * (1 + random.nextInt(_longestNameLength))}';
      final double width = await _pumpBar(
        tester,
        random,
        widest: i.isEven ? _widestPhone : widestWidth,
        repositoryChoice: _buildRepositoryChoice(repository),
      );

      final Rect search = tester.getRect(find.byType(SearchField));
      final Rect choice = tester.getRect(find.byKey(_repositoryKey));
      final String reason = 'width $width repository $repository';
      expect(
        choice.left - search.right,
        closeTo(_gap, _tolerance),
        reason: reason,
      );
      expect(
        choice.center.dy,
        closeTo(search.center.dy, _tolerance),
        reason: reason,
      );
      expect(
        search.width,
        closeTo(min(_widestSearch, width - _gap - choice.width), _tolerance),
        reason: reason,
      );
    }
  });

  testWidgets('test_requirement_filter_bar_property_search_alone_fills_the_'
      'row', (WidgetTester tester) async {
    final Random random = seededRandom(731102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = await _pumpBar(
        tester,
        random,
        widest: _widestPhone,
        repositoryChoice: null,
      );

      expect(
        tester.getSize(find.byType(SearchField)).width,
        closeTo(min(_widestSearch, width), _tolerance),
        reason: 'width $width',
      );
    }
  });

  testWidgets('test_requirement_filter_bar_property_importance_offers_any_'
      'and_each_word', (WidgetTester tester) async {
    final Random random = seededRandom(731103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpBar(
        tester,
        random,
        widest: widestWidth,
        repositoryChoice: null,
      );

      final SelectField<ImportanceFilter> importanceChoice = tester.widget(
        find.byType(SelectField<ImportanceFilter>),
      );
      expect(
        <String>[
          for (final SelectOption<ImportanceFilter> option
              in importanceChoice.entries
                  .whereType<SelectOption<ImportanceFilter>>())
            option.label,
        ],
        <String>[
          'Any importance',
          for (final RequirementImportance importance
              in RequirementImportance.values)
            labelImportance(importance),
        ],
      );
    }
  });
}
