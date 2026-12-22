import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/screens/skills/skill_form_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../../support/app_harness.dart';
import '../support/forwarding_library_repositories.dart';
import '../support/random_page_windows.dart';

const SectionRoute skillsSectionRoute = SectionRoute(AppSection.skills);

final class HeldSkillRepository extends ForwardingSkillRepository {
  HeldSkillRepository({required super.stored});

  Completer<void>? heldSave;
  Completer<void>? heldUndo;
  int saveCount = 0;
  int undoCount = 0;

  @override
  Future<Skill> createSkill(SkillDraft draft) async {
    await _waitForRelease();
    return await stored.createSkill(draft);
  }

  @override
  Future<Skill> updateSkill(SkillId skillId, SkillDraft draft) async {
    await _waitForRelease();
    return await stored.updateSkill(skillId, draft);
  }

  @override
  Future<Skill> undoLatestAgentChange(SkillId skillId) async {
    undoCount += 1;
    final Completer<void>? hold = heldUndo;
    if (hold != null) {
      await hold.future;
    }
    return await stored.undoLatestAgentChange(skillId);
  }

  Future<void> _waitForRelease() async {
    saveCount += 1;
    final Completer<void>? hold = heldSave;
    if (hold != null) {
      await hold.future;
    }
  }
}

final class SkillFormScreenPage {
  const SkillFormScreenPage({
    required this.navigation,
    required this.skillRepository,
  });

  final AppNavigation navigation;
  final HeldSkillRepository skillRepository;
}

AppNavigation openSkillFormRoutes(Skill? existingSkill) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: skillsSectionRoute,
  );
  if (existingSkill == null) {
    navigation.openRoute(const NewSkillRoute());
    navigation.openRoute(const NewSkillRoute());
    return navigation;
  }
  navigation.openRoute(SkillDetailRoute(existingSkill.id));
  navigation.openRoute(EditSkillRoute(existingSkill.id));
  return navigation;
}

Future<SkillFormScreenPage> pumpSkillFormScreen(
  WidgetTester tester,
  Random random, {
  required Skill? existingSkill,
  required List<Skill> storedSkills,
}) async {
  final AppDependencies gallery = buildGalleryDependencies();
  final HeldSkillRepository skillRepository = HeldSkillRepository(
    stored: FakeSkillRepository(
      skills: storedSkills,
      clock: gallery.clock,
      workspaceRepository: gallery.workspaceRepository,
    ),
  );
  final AppDependencies dependencies = replaceRepositories(
    gallery,
    skillRepository: skillRepository,
  );
  final AppNavigation navigation = openSkillFormRoutes(existingSkill);
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: SkillFormScreen(
      existingSkill: existingSkill,
      draftingRoute: null,
      skillRepository: skillRepository,
      workspaceRepository: dependencies.workspaceRepository,
      projectRepository: dependencies.projectRepository,
      navigation: navigation,
    ),
  );
  return SkillFormScreenPage(
    navigation: navigation,
    skillRepository: skillRepository,
  );
}
