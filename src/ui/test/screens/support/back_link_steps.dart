import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';

Future<void> tapBackLink(WidgetTester tester) async {
  final Finder backLink = find.byType(BackLinkButton);
  await tester.ensureVisible(backLink);
  await tester.tap(backLink);
  await pumpFrames(tester);
}
