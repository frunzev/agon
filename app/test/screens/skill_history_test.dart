import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/skill_change.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/list_harness.dart';
import '../support/random_inputs.dart';

const SkillId _changedSkillId = SkillId('skill-changed');
const String _personEditTitle = 'Changed by you';
const String _approvedTitle = 'Improved by an agent, approved by you';
const String _automaticTitle = 'Improved by an agent automatically';
const List<String> _rowTitles = <String>[
  _personEditTitle,
  _approvedTitle,
  _automaticTitle,
];
const int _shownChangeCount = 5;

SkillChangeOrigin _randomOrigin(Random random) {
  return pickOne(random, <SkillChangeOrigin>[
    const PersonEdit(),
    const ApprovedAgentRun(GalleryRunIds.release41),
    const AutomaticAgentRun(RunId('run-unknown')),
  ]);
}

List<SkillChange> _randomHistory(Random random) {
  final int count = random.nextInt(8);
  return <SkillChange>[
    for (int i = 0; i < count; i += 1)
      SkillChange(
        origin: _randomOrigin(random),
        savedAt: galleryDaysAgo(count - i + 1),
        replacedInstructions: 'Version $i',
      ),
  ];
}

Skill _buildChangedSkill(List<SkillChange> history) {
  return Skill(
    id: _changedSkillId,
    name: 'changed',
    summary: 'A skill with changes',
    instructions: 'Current version',
    scope: const Scope.everywhere(),
    usage: SkillUsage.automatic,
    source: SkillSource.created,
    improvement: SkillImprovement.auto,
    history: history,
  );
}

int _countRowTitles() {
  int count = 0;
  for (final String title in _rowTitles) {
    count += find.text(title).evaluate().length;
  }
  return count;
}

void main() {
  testWidgets(
    'test_skill_history_section_property_undo_only_for_newest_agent_change',
    (WidgetTester tester) async {
      final Random random = seededRandom(9741);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final List<SkillChange> history = _randomHistory(random);
        await tester.pumpWidget(const SizedBox.shrink());
        await pumpApp(
          tester,
          size: desktopSize,
          route: const SkillDetailRoute(_changedSkillId),
          dependencies: buildDependenciesWithSkills(<Skill>[
            _buildChangedSkill(history),
          ]),
        );

        final bool isAgentChangeNewest =
            history.isNotEmpty && history.last.origin is AgentRunOrigin;
        final Matcher undoCount = isAgentChangeNewest
            ? findsOneWidget
            : findsNothing;
        expect(find.text('Undo'), undoCount);
        expect(_countRowTitles(), min(history.length, _shownChangeCount));
        expect(
          find.text('No changes yet.'),
          history.isEmpty ? findsOneWidget : findsNothing,
        );
        expect(find.text('Auto'), findsOneWidget);
      }
    },
  );
}
