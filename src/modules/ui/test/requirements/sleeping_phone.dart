import 'dart:async';
import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../shared/bridge/node/support/feed_poll_transport.dart';
import '../shared/data/node_backed/support/simulated_approval_node.dart';
import '../shared/data/node_backed/support/simulated_node_replies.dart';
import '../shared/data/node_backed/support/synchronization_rig.dart';
import '../support/gallery/gallery_identifiers.dart';
import 'live_task_world.dart';

const int _changesForgottenByTheServer = 1000;
const int _turnsToCatchUp = 40;

final class SleepingPhone {
  final SimulatedApprovalNode _node = SimulatedApprovalNode(
    thisDeviceId: GalleryDeviceIds.airLaptop.value,
  );
  Completer<void> _wakening = Completer<void>();
  int _latestSequence = 1;
  late final NodeCommandChannel _channel = NodeCommandChannel(
    transport: FeedPollTransport(answer: _answer),
  );
  late final NodeBackedApprovalRepository approvals =
      NodeBackedApprovalRepository(channel: _channel);
  late final NodeSynchronization synchronization = NodeSynchronization(
    channel: _channel,
    repositoriesInLoadOrder: <NodeSynchronized>[approvals],
    retryDelay: Duration.zero,
    recheckAppServer: AppServerRecheckCounter().recheck,
  );

  void missPushRequest({required String taskTitle, required String branch}) {
    final String approvalId = 'approval-$taskTitle';
    _node.approvals[approvalId] = <String, Object?>{
      'id': approvalId,
      'run_id': identifyLiveRun(taskTitle).value,
      'action': <String, Object?>{
        'kind': 'push_commits',
        'repository': 'github.com/acme/app',
        'branch': branch,
        'commits': <String>['Fix the login'],
      },
      'requested_by': GalleryDeviceIds.officeServer.value,
      'requested_at': simulatedMoment,
      'decision': null,
      'is_withdrawn': false,
    };
    _latestSequence += _changesForgottenByTheServer;
  }

  Future<void> wake() async {
    _wakening.complete();
    _wakening = Completer<void>();
    await letFeedTurnsPass(_turnsToCatchUp);
  }

  Future<String> _answer(String inputJson) async {
    final JsonObject command = decodeObject(jsonDecode(inputJson));
    final Object? afterSequence = command['after'];
    if (afterSequence == null) {
      return _node.answer(inputJson);
    }
    if (afterSequence == _latestSequence) {
      await _wakening.future;
    }
    return encodeEventsReply(<Object?>[], latestSequence: _latestSequence);
  }
}
