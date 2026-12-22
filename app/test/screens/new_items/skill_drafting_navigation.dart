import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import 'library_draft_review_steps.dart';

AppNavigation openSkillDraftingNavigation() {
  final AppNavigation navigation = newSkillsNavigation();
  navigation.openRoute(const NewSkillRoute());
  navigation.openRoute(ItemDraftingRoute(const NewSkillRoute()));
  return navigation;
}
