import 'dart:async';

import 'package:agent_orchestration/features/agents/edit_skills/skill_history_section.dart';
import 'package:agent_orchestration/features/agents/edit_skills/skill_text.dart';
import 'package:agent_orchestration/features/agents/shared/scope_text.dart';
import 'package:agent_orchestration/features/agents/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/skill_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:flutter/widgets.dart';

const SectionRoute _skillsRoute = SectionRoute(AppSection.skills);

class SkillDetailScreen extends ScopedLibraryScreen {
  const SkillDetailScreen({
    required this.skillId,
    required this.skillRepository,
    required this.workflowRepository,
    required this.jobRepository,
    required this.taskRepository,
    required super.workspaceRepository,
    required super.projectRepository,
    required this.clock,
    required super.navigation,
    super.key,
  });

  final SkillId skillId;
  final SkillRepository skillRepository;
  final WorkflowRepository workflowRepository;
  final JobRepository jobRepository;
  final TaskRepository taskRepository;
  final Clock clock;

  @override
  List<Listenable> get watchedRepositories => <Listenable>[
    skillRepository,
    workflowRepository,
    jobRepository,
    taskRepository,
  ];

  @override
  Widget buildPage(BuildContext context, ScopeCatalog catalog) {
    final Skill skill = skillRepository.findSkill(skillId);
    final List<Workflow> workflows = workflowRepository.listWorkflows();

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: skill.name,
          summary: <TextSegment>[TextSegment(skill.summary)],
          backLink: BackLink(
            label: 'Skills',
            onPressed: () => navigation.returnTo(_skillsRoute),
          ),
        ),
        Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AppSpacing.space6,
          children: <Widget>[
            SplitLayout(
              start: PageSection(
                title: 'How agents use it',
                children: <Widget>[_buildFacts(skill, workflows, catalog)],
              ),
              end: PageSection(
                title: 'Instructions',
                children: <Widget>[WrappedCodeBlock(text: skill.instructions)],
              ),
            ),
            SplitLayout(
              start: SkillHistorySection(
                history: skill.history,
                taskRepository: taskRepository,
                workflows: workflows,
                now: clock.now(),
                onUndo: () => _undoLatestAgentChange(context, skill),
              ),
              end: const SizedBox.shrink(),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildFacts(
    Skill skill,
    List<Workflow> workflows,
    ScopeCatalog catalog,
  ) {
    final String users = describeSkillUsers(
      skillId: skill.id,
      workflows: workflows,
      jobs: jobRepository.listJobs(),
      tasks: taskRepository.listTasks(),
    );

    return FactList(
      facts: <Fact>[
        Fact(
          term: 'When agents use it',
          description: <TextSegment>[TextSegment(skill.usage.label)],
        ),
        Fact(
          term: 'Agents may improve it',
          description: <TextSegment>[TextSegment(skill.improvement.label)],
        ),
        Fact.chips(
          term: 'Applies to',
          chips: describeScopeChips(skill.scope, catalog),
        ),
        Fact(term: 'Used by', description: <TextSegment>[TextSegment(users)]),
      ],
    );
  }

  Future<void> _undoLatestAgentChange(BuildContext context, Skill skill) {
    return runShowingRefusal(
      context: context,
      title: skill.name,
      actionLabel: undoAgentChangeLabel,
      action: () => skillRepository.undoLatestAgentChange(skill.id),
    );
  }
}
