import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/use_old_copy_dialog.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/periodic_refresh.dart';
import 'package:flutter_test/flutter_test.dart';

import 'pending_app_starts.dart';

Future<void> answerOldCopySearch(
  WidgetTester tester,
  PendingAppStarts starts,
  OldCopy? kept,
) {
  return _answerNextLook(
    tester,
    starts,
    OldCopyFinding(isServerBack: false, oldCopy: kept),
  );
}

Future<void> answerThatServerIsBack(
  WidgetTester tester,
  PendingAppStarts starts,
) {
  return _answerNextLook(
    tester,
    starts,
    const OldCopyFinding(isServerBack: true, oldCopy: null),
  );
}

Future<void> _answerNextLook(
  WidgetTester tester,
  PendingAppStarts starts,
  OldCopyFinding finding,
) async {
  await tester.pump(refreshInterval);
  starts.oldCopySearches.last.complete(finding);
  await tester.pump();
  await tester.pump();
}

Future<void> confirmOldCopy(WidgetTester tester) async {
  final Finder confirmation = find.descendant(
    of: find.byType(AppDialog),
    matching: find.text(useOldCopyLabel),
  );
  await tester.tap(confirmation);
  await tester.pump();
  await tester.pump();
}
