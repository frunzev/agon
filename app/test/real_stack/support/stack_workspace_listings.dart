import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/catalog_views.dart' as node;
import 'package:agent_orchestration/bridge/commands/device_commands.dart'
    as node;

import 'real_stack.dart';
import 'stack_waiting.dart';

Future<List<node.WorkspaceView>> listNodeWorkspaces(
  WidgetTester tester, {
  required RealStack stack,
}) {
  return askNode(
    tester,
    () => stack.channel.execute(const node.ListWorkspacesCommand()),
  );
}
