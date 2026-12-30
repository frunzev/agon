import 'dart:math';

import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../bridge/support/scripted_node_transport.dart';
import 'announced_race_channels.dart';
import 'out_of_order_replies.dart';

const Set<String> _ruleChangeCommands = <String>{
  'create_rule',
  'update_rule',
  'delete_rule',
  'set_rule_enabled',
};

typedef AnnouncedRuleRepositories = ({
  AnnouncingNodeAnswer announcements,
  OutOfOrderReplyTransport transport,
  NodeBackedWorkspaceRepository workspaces,
  NodeBackedRuleRepository rules,
});

Future<AnnouncedRuleRepositories> openHeldRuleRepositories({
  required NodeAnswer answer,
  required Random random,
}) async {
  final AnnouncedRaceChannel raced = await openAnnouncedRaceChannel(
    answer: answer,
    changeCommands: _ruleChangeCommands,
    random: random,
  );
  final NodeBackedRuleRepository rules = NodeBackedRuleRepository(
    channel: raced.channel,
    workspaceRepository: raced.workspaces,
  );
  await rules.load();
  raced.transport.isHoldingReplies = true;
  return (
    announcements: raced.announcements,
    transport: raced.transport,
    workspaces: raced.workspaces,
    rules: rules,
  );
}
