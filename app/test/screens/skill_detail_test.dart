import 'dart:math';

import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';
import 'support/library_item_pages.dart';

void main() {
  testWidgets('test_skills_screen_property_a_row_opens_its_skill', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9711);
    final GalleryDesktopSection page = await openGalleryDesktopSection(
      tester,
      AppSection.skills,
    );
    final AppNavigation navigation = page.navigation;

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Skill skill = pickOne(
        random,
        page.dependencies.skillRepository.listSkills(),
      );
      await tapVisible(tester, find.text(skill.name));
      await pumpFrames(tester);

      expect(navigation.currentRoute, SkillDetailRoute(skill.id));
      expect(find.text(skill.instructions.split('\n').first), findsOne);
      navigation.closeRoute();
      await pumpFrames(tester);
    }
  });
}
