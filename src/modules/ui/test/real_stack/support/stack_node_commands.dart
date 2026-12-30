import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_waiting.dart';

Future<Reply> executeOnNode<Reply>(
  WidgetTester tester, {
  required RealStack stack,
  required NodeCommand<Reply> command,
}) {
  return askNode(tester, () => stack.channel.execute(command));
}
