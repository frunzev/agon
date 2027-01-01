import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_decisions.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_approvals.dart';
import '../../../support/gallery_approval_requests.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

final List<ApprovalRequest> _requestsWithCode = <ApprovalRequest>[
  for (final ApprovalRequest request in galleryApprovals)
    if (request.action is PushCommitsAction) request,
  galleryRunCommandApproval,
  galleryImproveSkillApproval,
];

void main() {
  testWidgets('test_build_approval_decision_property_code_has_the_fill_of_the_'
      'page', (WidgetTester tester) async {
    final Random random = seededRandom(270401);

    for (final ApprovalRequest request in _requestsWithCode) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: Builder(
          builder: (BuildContext context) => buildApprovalDecision(
            context: context,
            request: request,
            dependencies: buildDependenciesWithApprovals(<ApprovalRequest>[
              request,
            ]),
          ),
        ),
      );

      final Finder block = find.byWidgetPredicate(
        (Widget widget) => widget is CodeBlock || widget is WrappedCodeBlock,
      );
      final Container frame = tester.widget<Container>(
        find.descendant(of: block, matching: find.byType(Container)).first,
      );
      final BoxDecoration decoration = frame.decoration! as BoxDecoration;
      expect(decoration.color, tester.element(block).colors.paper);
    }
  });
}
