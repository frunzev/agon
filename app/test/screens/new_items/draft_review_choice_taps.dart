import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/new_items/new_item_texts.dart';

import '../support/random_page_windows.dart';
import 'library_draft_review_steps.dart';

Future<void> tapReviewChoiceAndExpectItRouted(
  WidgetTester tester, {
  required RecordedDraftCallbacks records,
  required bool approves,
}) async {
  await tapShownText(tester, approves ? approveLabel : cancelReviewLabel);
  await tester.pump();

  expect(records.cancels.count, approves ? 0 : 1);
  expect(records.approvals, hasLength(approves ? 1 : 0));
}
