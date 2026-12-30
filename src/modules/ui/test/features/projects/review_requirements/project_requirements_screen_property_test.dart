import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/projects/review_requirements/project_requirements_screen.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import 'support/requirement_board_steps.dart';
import 'support/requirements_screen_rig.dart';

const String _requirementsLabel = 'Requirements';
const ProjectRoute _projectRoute = ProjectRoute(GalleryProjectIds.acmeApp);

void main() {
  testWidgets('test_requirements_tab_property_a_person_reviews_and_returns', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsScreenRig rig = RequirementsScreenRig(random);
      final AppNavigation navigation = await openRequirementsApp(
        tester,
        random: random,
        rig: rig,
        route: _projectRoute,
      );
      await tapVisible(tester, find.byTooltip(_requirementsLabel));
      await pumpFrames(tester);
      expect(navigation.currentRoute, requirementsRoute);
      expect(readRows(tester).length, rig.samples.length);

      final RequirementScenario scenario = await openRandomRow(tester, random);
      await tapRowButton(tester, scenario, 'Approve');
      await chooseImportance(tester, scenario, RequirementImportance.high);
      final List<RequirementReview> reviews = await rig
          .dependencies
          .requirementReviewRepository
          .listReviews(GalleryProjectIds.acmeApp);
      expect(reviews.single.key.scenario, scenario.name);
      expect(reviews.single.isApproved, isTrue);
      expect(reviews.single.importance, RequirementImportance.high);

      final PageHeader header = tester.widget<PageHeader>(
        find.descendant(
          of: find.byType(ProjectRequirementsScreen),
          matching: find.byType(PageHeader),
        ),
      );
      await tapVisible(tester, find.text(header.backLink!.label).first);
      await pumpFrames(tester);
      expect(navigation.currentRoute, _projectRoute);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_ask_agon_property_fills_and_focuses_the_message_box', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(731502);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await openRequirementsApp(
        tester,
        random: random,
        rig: RequirementsScreenRig(random),
        route: requirementsRoute,
      );
      final RequirementScenario scenario = await openRandomRow(tester, random);
      await tapRowButton(tester, scenario, 'Ask Agon');

      expect(navigation.isAgonOpen, isTrue);
      expect(navigation.agonMessageFocus.hasFocus, isTrue);
      expect(navigation.agonMessage.text, buildAskAgonMessage(scenario));
      expect(
        find.descendant(
          of: find.byType(AgonMessageBox),
          matching: find.text(buildAskAgonMessage(scenario)),
        ),
        findsOneWidget,
      );
      expect(tester.takeException(), isNull);
    }
  });
}
