import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';
import 'package:agent_orchestration/presentation/rule_text.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/presentation/scope_text.dart';
import 'package:agent_orchestration/screens/agon/ask_agon_button.dart';
import 'package:agent_orchestration/screens/rules.dart';
import 'package:agent_orchestration/screens/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/label_chip.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/split_layout.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

class RulesScreen extends ScopedLibraryScreen {
  const RulesScreen({
    required this.ruleRepository,
    required super.workspaceRepository,
    required super.projectRepository,
    required super.navigation,
    super.key,
  });

  final RuleRepository ruleRepository;

  @override
  List<Listenable> get watchedRepositories => <Listenable>[ruleRepository];

  @override
  Widget buildPage(BuildContext context, ScopeCatalog catalog) {
    final List<Rule> rules = ruleRepository.listRules();

    if (rules.isEmpty) {
      return AppPage(
        children: <Widget>[
          const PageHeader(title: 'Rules'),
          EmptyState(
            title: 'No rules yet',
            message:
                'Tell Agon what every agent must follow, like never pushing to '
                "main, and each run's AGENTS.md gets it.",
            action: AskAgonButton(navigation: navigation),
          ),
        ],
      );
    }

    final Workspace workspace = workspaceRepository.currentWorkspace();
    final List<Project> projects = projectRepository.listProjects(
      workspace.id,
    );
    final Widget ruleList = ResponsiveList.plain(
      rows: <ListRowData>[
        for (final Rule rule in rules) _buildRow(context, rule, catalog),
      ],
    );

    return AppPage(
      children: <Widget>[
        const PageHeader(
          title: 'Rules',
          summary: <TextSegment>[
            TextSegment(
              "Each run's AGENTS.md gets the rules for its project.",
            ),
          ],
        ),
        if (projects.isEmpty)
          ruleList
        else
          SplitLayout(
            proportion: SplitProportion.wideStart,
            start: ruleList,
            end: AgentsMarkdownPreview(
              rules: rules,
              workspaceId: workspace.id,
              project: projects.first,
            ),
          ),
      ],
    );
  }

  ListRowData _buildRow(
    BuildContext context,
    Rule rule,
    ScopeCatalog catalog,
  ) {
    final RuleDetailRoute rulePage = RuleDetailRoute(rule.id);

    return ListRowData(
      key: ValueKey<RuleId>(rule.id),
      main: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(rule.title, style: context.textStyles.bodyBold),
          const SizedBox(height: AppSpacing.space1),
          Text(rule.details, style: context.textStyles.smallMuted),
          const SizedBox(height: AppSpacing.space1),
          ChipList(describeScopeChips(rule.scope, catalog)),
        ],
      ),
      end: StatusLabel(text: describeRuleStatus(rule), tone: StatusTone.muted),
      onTap: () => navigation.openRoute(rulePage),
    );
  }
}
