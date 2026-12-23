import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';
import 'package:agent_orchestration/presentation/rule_text.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/presentation/scope_text.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';
import 'package:agent_orchestration/screens/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const SectionRoute _rulesRoute = SectionRoute(AppSection.rules);

class RuleDetailScreen extends ScopedLibraryScreen {
  const RuleDetailScreen({
    required this.ruleId,
    required this.ruleRepository,
    required super.workspaceRepository,
    required super.projectRepository,
    required super.navigation,
    super.key,
  });

  final RuleId ruleId;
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
            onPressed: () => navigation.returnTo(_rulesRoute),
          ),
        ),
        FactList(
          facts: <Fact>[
            Fact(
              term: 'Details',
              description: <TextSegment>[TextSegment(rule.details)],
            ),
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
