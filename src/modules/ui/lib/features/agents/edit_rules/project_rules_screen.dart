import 'package:agent_orchestration/features/agents/edit_rules/project_rules.dart';
import 'package:agent_orchestration/features/agents/edit_rules/rule_switch.dart';
import 'package:agent_orchestration/features/agents/edit_rules/rule_text.dart';
import 'package:agent_orchestration/features/agents/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/api.dart';
import 'package:agent_orchestration/shared/chat/work_fold.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/material.dart';

class ProjectRulesScreen extends ScopedLibraryScreen {
  const ProjectRulesScreen({
    required this.projectId,
    required this.ruleRepository,
    required super.workspaceRepository,
    required super.projectRepository,
    required super.navigation,
    super.key,
  });

  final ProjectId projectId;
  final RuleRepository ruleRepository;

  @override
  List<Listenable> get watchedRepositories => <Listenable>[ruleRepository];

  @override
  Widget buildPage(BuildContext context, ScopeCatalog catalog) {
    final Project project = projectRepository.findProject(projectId);
    final List<Rule> rules = findProjectRules(
      ruleRepository.listRules(),
      project,
    );
    final List<Rule> usedRules = rules
        .where((Rule rule) => rule.enabled)
        .toList();
    final List<Rule> unusedRules = rules
        .where((Rule rule) => !rule.enabled)
        .toList();

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: 'Rules',
          summary: <TextSegment>[
            TextSegment('What agents follow in ${project.name}.'),
          ],
          backLink: BackLink(
            label: project.name,
            onPressed: () => navigation.returnTo(ProjectRoute(projectId)),
          ),
        ),
        if (rules.isEmpty)
          EmptyState(
            title: 'No rules yet',
            message: 'Tell Agon what agents must follow in ${project.name}.',
            action: AskAgonButton(navigation: navigation),
          )
        else
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: _buildGroups(usedRules, project, catalog),
          ),
        if (unusedRules.isNotEmpty)
          WorkFold.closed(
            title: offerUnusedRules(unusedRules.length),
            lines: _buildGroups(unusedRules, project, catalog),
          ),
      ],
    );
  }

  List<Widget> _buildGroups(
    List<Rule> rules,
    Project project,
    ScopeCatalog catalog,
  ) {
    final List<Widget> groups = <Widget>[];
    for (final RuleReach reach in RuleReach.values) {
      final List<Rule> reaching = <Rule>[
        for (final Rule rule in rules)
          if (findRuleReach(rule, catalog) == reach) rule,
      ];
      if (reaching.isNotEmpty) {
        groups.add(
          ListGroup(
            label: _labelGroup(reach, project),
            count: reaching.length,
            list: ResponsiveList.plain(
              rows: <ListRowData>[
                for (final Rule rule in reaching)
                  _buildRow(rule, reach, project),
              ],
            ),
          ),
        );
      }
    }
    return groups;
  }

  String _labelGroup(RuleReach reach, Project project) {
    return switch (reach) {
      RuleReach.oneProject => 'Only ${project.name}',
      RuleReach.severalProjects => 'Shared with other projects',
      RuleReach.allProjects => 'From all projects',
    };
  }

  ListRowData _buildRow(Rule rule, RuleReach reach, Project project) {
    return ListRowData(
      key: ValueKey<RuleId>(rule.id),
      lead: const RowLead(icon: AppIconKind.rules, tone: RowLeadTone.muted),
      main: ListRowMain(
        title: rule.title,
        subtitle: <TextSegment>[
          if (rule.details.isNotEmpty) TextSegment(rule.details),
        ],
      ),
      end: reach == RuleReach.oneProject
          ? RuleSwitch(
              rule: rule,
              semanticLabel: 'Use "${rule.title}" in ${project.name}',
              ruleRepository: ruleRepository,
            )
          : _buildStatus(rule),
      onTap: () =>
          navigation.openRoute(RuleDetailRoute.ofProject(rule.id, projectId)),
    );
  }

  StatusLabel _buildStatus(Rule rule) {
    return StatusLabel(
      text: describeRuleStatus(rule),
      tone: rule.enabled ? StatusTone.normal : StatusTone.muted,
      icon: rule.enabled ? AppIconKind.check : null,
    );
  }
}
