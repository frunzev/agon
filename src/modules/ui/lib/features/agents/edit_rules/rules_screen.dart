import 'package:agent_orchestration/features/agents/edit_rules/rule_switch.dart';
import 'package:agent_orchestration/features/agents/shared/scope_text.dart';
import 'package:agent_orchestration/features/agents/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/api.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/label_chip.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

final List<ListColumn> _columns = List<ListColumn>.unmodifiable(<ListColumn>[
  ListColumn.flexible(label: 'Rule', flex: 1),
  const ListColumn.trailing(label: 'On'),
]);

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
    final List<Rule> rules = orderByName(
      ruleRepository.listRules(),
      (Rule rule) => rule.title,
    );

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
        ResponsiveList(
          columns: _columns,
          rows: <ListRowData>[
            for (final Rule rule in rules) _buildRow(context, rule, catalog),
          ],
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
    final List<String> chips = listNarrowestPlaces(rule.scope, catalog);

    return ListRowData(
      key: ValueKey<RuleId>(rule.id),
      lead: const RowLead(icon: AppIconKind.rules, tone: RowLeadTone.muted),
      main: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpacing.space1,
        children: <Widget>[
          Text(rule.title, style: context.textStyles.bodyBold),
          if (rule.details.isNotEmpty)
            Text(rule.details, style: context.textStyles.smallMuted),
          if (chips.isNotEmpty) ChipList(chips),
        ],
      ),
      end: RuleSwitch(
        rule: rule,
        semanticLabel: 'Use "${rule.title}"',
        ruleRepository: ruleRepository,
      ),
      onTap: () => navigation.openRoute(rulePage),
    );
  }
}
