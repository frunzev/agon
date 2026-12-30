import 'package:agent_orchestration/features/agents/edit_rules/rule_text.dart';
import 'package:agent_orchestration/features/agents/shared/scope_text.dart';
import 'package:agent_orchestration/features/agents/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/lead_text.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

class RuleDetailScreen extends ScopedLibraryScreen {
  const RuleDetailScreen({
    required this.ruleId,
    required this.listRoute,
    required this.ruleRepository,
    required super.workspaceRepository,
    required super.projectRepository,
    required super.navigation,
    super.key,
  });

  final RuleId ruleId;
  final AppRoute listRoute;
  final RuleRepository ruleRepository;

  @override
  List<Listenable> get watchedRepositories => <Listenable>[ruleRepository];

  @override
  Widget buildPage(BuildContext context, ScopeCatalog catalog) {
    final Rule rule = ruleRepository.findRule(ruleId);

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: rule.title,
          backLink: BackLink(
            label: 'Rules',
            onPressed: () => navigation.returnTo(listRoute),
          ),
        ),
        if (rule.details.isNotEmpty) LeadText(rule.details),
        FactList(
          facts: <Fact>[
            Fact.chips(
              term: 'Applies to',
              chips: describeScopeChips(rule.scope, catalog),
            ),
            Fact(
              term: 'Status',
              description: <TextSegment>[
                TextSegment(describeRuleStatus(rule)),
              ],
            ),
            Fact(
              term: 'Added',
              description: <TextSegment>[
                TextSegment(formatCalendarDate(rule.addedAt)),
              ],
            ),
          ],
        ),
      ],
    );
  }
}
