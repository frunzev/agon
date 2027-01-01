import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_agent.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'random_listed_tasks.dart';

const double _realLetterWidthShare = 0.5;
const int _leastExtraNumber = 2;
const int _extraNumberSpan = 8;
const List<AgentKind> _agentsWithExtraLogins = <AgentKind>[
  AgentKind.claudeCode,
  AgentKind.codex,
];

TaskRow _buildRow(Random random, AgentChoice choice) {
  return TaskRow(
    listed: ListedTask(
      task: randomListedTask(random, 0),
      latestRun: null,
      approvals: const <ApprovalRequest>[],
      questions: const <OpenPersonStep>[],
      keptBranches: const <KeptBranch>[],
    ),
    line: randomWordPhrase(random),
    agent: TaskAgentLabel(choice: choice, catalog: galleryAgentCatalog),
    projectName: 'project',
    end: const SizedBox.shrink(),
    onOpened: () {},
  );
}

void main() {
  testWidgets('test_task_row_property_an_extra_login_shows_its_whole_model', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270395);
    tester.platformDispatcher.textScaleFactorTestValue = _realLetterWidthShare;
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);

    for (final AgentKind agent in _agentsWithExtraLogins) {
      final AgentOffer offer = galleryAgentCatalog.findOffer(agent)!;
      for (final AgentModel model in offer.models) {
        final AgentChoice choice = AgentChoice(
          agent: agent,
          subscriptionNumber:
              _leastExtraNumber + random.nextInt(_extraNumberSpan),
          model: model.identifier,
        );
        await pumpScrollableAtWidth(
          tester,
          width: randomWidth(
            random,
            least: LayoutSize.largeMinimumWidth,
            most: widestWidth,
          ),
          child: _buildRow(random, choice),
        );

        final RenderParagraph shownName = tester.renderObject(
          find.descendant(
            of: find.textContaining(model.name),
            matching: find.byType(RichText),
          ),
        );
        expect(shownName.didExceedMaxLines, isFalse, reason: model.name);
      }
    }
  });
}
