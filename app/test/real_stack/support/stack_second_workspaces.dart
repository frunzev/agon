import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_waiting.dart';
import 'stack_workspaces.dart';

Future<RealStack> openStackWithSecondWorkspace(
  WidgetTester tester, {
  required String workspaceName,
}) async {
  final RealStack stack = await RealStack.openWithAccount(tester);
  await waitUntilShown(tester, findRailWorkspaceName(homeWorkspaceName));
  await createWorkspaceThroughSwitcher(tester, workspaceName: workspaceName);
  await waitUntilShown(tester, findRailWorkspaceName(workspaceName));
  return stack;
}
