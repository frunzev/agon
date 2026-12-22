import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/screens/new_items/library_draft_reviews.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../../support/app_harness.dart';
import '../../skills/skill_form_screen_page.dart';
import '../../support/held_save_repositories.dart';

typedef SkillReviewScene = ({
  SkillDraftReview review,
  HeldSkillRepository skills,
  AppNavigation navigation,
});

typedef RuleReviewScene = ({
  RuleDraftReview review,
  SaveHold saveHold,
  AppNavigation navigation,
});

AppNavigation _openNewPage(DraftableFormRoute newPage) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: SectionRoute(newPage.section),
  );
  navigation.openRoute(newPage);
  navigation.openRoute(ItemDraftingRoute(newPage));
  return navigation;
}

SkillReviewScene openSkillReview() {
  final AppDependencies gallery = buildGalleryDependencies();
  final HeldSkillRepository skills = HeldSkillRepository(
    stored: gallery.skillRepository,
  );
  final AppNavigation navigation = _openNewPage(const NewSkillRoute());
  return (
    review: SkillDraftReview(
      skillRepository: skills,
      workspaceRepository: gallery.workspaceRepository,
      projectRepository: gallery.projectRepository,
      navigation: navigation,
    ),
    skills: skills,
    navigation: navigation,
  );
}

RuleReviewScene openRuleReview() {
  final AppDependencies gallery = buildGalleryDependencies();
  final SaveHold saveHold = SaveHold();
  final AppDependencies dependencies = replaceRepositories(
    gallery,
    ruleRepository: HeldRuleRepository(
      stored: gallery.ruleRepository,
      saveHold: saveHold,
    ),
  );
  final AppNavigation navigation = _openNewPage(
    const NewRuleRoute(presetProjectId: null),
  );
  return (
    review: RuleDraftReview(
      ruleRepository: dependencies.ruleRepository,
      workspaceRepository: dependencies.workspaceRepository,
      projectRepository: dependencies.projectRepository,
      navigation: navigation,
    ),
    saveHold: saveHold,
    navigation: navigation,
  );
}
