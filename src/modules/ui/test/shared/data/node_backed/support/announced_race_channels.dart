import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../bridge/support/scripted_node_transport.dart';
import 'out_of_order_replies.dart';

typedef AnnouncedRaceChannel = ({
  AnnouncingNodeAnswer announcements,
  OutOfOrderReplyTransport transport,
  NodeCommandChannel channel,
  NodeBackedWorkspaceRepository workspaces,
});

Future<AnnouncedRaceChannel> openAnnouncedRaceChannel({
  required NodeAnswer answer,
  required Set<String> changeCommands,
  required Random random,
}) async {
  final AnnouncingNodeAnswer announcements = AnnouncingNodeAnswer(
    answer: answer,
    changeCommands: changeCommands,
  );
  final OutOfOrderReplyTransport transport = OutOfOrderReplyTransport(
    answer: announcements.answerAndAnnounce,
    random: random,
  );
  final NodeCommandChannel channel = NodeCommandChannel(transport: transport);
  final NodeBackedWorkspaceRepository workspaces = await openRaceWorkspaces(
    channel,
  );
  return (
    announcements: announcements,
    transport: transport,
    channel: channel,
    workspaces: workspaces,
  );
}
