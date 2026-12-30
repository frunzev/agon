import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/skill_change.dart';

import '../rules/everywhere_scope.dart';
import 'gallery_identifiers.dart';
import 'gallery_moments.dart';

final OnlyWorkspaces _inAcme = OnlyWorkspaces(const <WorkspaceId>[
  GalleryWorkspaceIds.acme,
]);

final List<SkillChange> _iosReleaseHistory = <SkillChange>[
  SkillChange(origin: const PersonEdit(), savedAt: galleryDaysAgo(5)),
  SkillChange(
    origin: const AutomaticAgentRun(GalleryRunIds.featurePipeline12),
    savedAt: galleryDaysAgo(3),
  ),
  SkillChange(
    origin: const ApprovedAgentRun(GalleryRunIds.release41),
    savedAt: galleryToday(12, 9),
  ),
];

final List<Skill> gallerySkills = List<Skill>.unmodifiable(<Skill>[
  Skill(
    id: GallerySkillIds.iosRelease,
    name: 'ios-release',
    summary: 'Build, sign and upload the iOS app',
    instructions: 'Build the release scheme.\nSign it.\nUpload it.',
    scope: Scope(
      workspaces: _inAcme,
      projects: OnlyProjects(const <ProjectId>[GalleryProjectIds.acmeApp]),
    ),
    usage: SkillUsage.automatic,
    source: SkillSource.created,
    improvement: SkillImprovement.askMe,
    history: _iosReleaseHistory,
  ),
  Skill(
    id: GallerySkillIds.codeReview,
    name: 'code-review',
    summary: 'Check a change for bugs and risky edits',
    instructions: 'Read the diff.\nList bugs and risky edits.',
    scope: everywhereScope,
    usage: SkillUsage.automatic,
    source: SkillSource.created,
    improvement: SkillImprovement.never,
    history: const <SkillChange>[],
  ),
  Skill(
    id: GallerySkillIds.gitCleanup,
    name: 'git-cleanup',
    summary: 'Find and delete merged branches',
    instructions: 'List merged branches.\nDelete the old ones.',
    scope: Scope(workspaces: _inAcme, projects: const AllProjects()),
    usage: SkillUsage.whenChosen,
    source: SkillSource.created,
    improvement: SkillImprovement.never,
    history: const <SkillChange>[],
  ),
  Skill(
    id: GallerySkillIds.writeTests,
    name: 'write-tests',
    summary: 'Write failing tests before changing code',
    instructions: 'Write a failing test.\nMake it pass.',
    scope: everywhereScope,
    usage: SkillUsage.whenChosen,
    source: SkillSource.builtIn,
    improvement: SkillImprovement.never,
    history: const <SkillChange>[],
  ),
]);

final List<Rule> galleryRules = List<Rule>.unmodifiable(<Rule>[
  Rule(
    id: const RuleId('rule-never-push-to-main'),
    title: 'Never push to main',
    details: 'Open a pull request instead.',
    scope: everywhereScope,
    enabled: true,
    addedAt: galleryDaysAgo(40),
  ),
  Rule(
    id: const RuleId('rule-test-before-changing-code'),
    title: 'Test before changing code',
    details: 'Write a failing test first, then make it pass.',
    scope: everywhereScope,
    enabled: true,
    addedAt: galleryDaysAgo(30),
  ),
  Rule(
    id: const RuleId('rule-follow-app-style-guide'),
    title: 'Follow the app style guide',
    details: 'For any text a customer will read.',
    scope: Scope(
      workspaces: _inAcme,
      projects: OnlyProjects(const <ProjectId>[GalleryProjectIds.acmeApp]),
    ),
    enabled: true,
    addedAt: galleryDaysAgo(20),
  ),
  Rule(
    id: const RuleId('rule-ask-before-adding-dependency'),
    title: 'Ask before adding a dependency',
    details: 'Explain why it is needed.',
    scope: Scope(workspaces: _inAcme, projects: const AllProjects()),
    enabled: false,
    addedAt: galleryDaysAgo(10),
  ),
]);
