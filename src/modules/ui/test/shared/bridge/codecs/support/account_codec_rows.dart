import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/agent_login_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/person_step_values.dart';

import '../../support/agent_login_command_shapes.dart';
import '../../support/random_account_json.dart';
import '../../support/random_branching_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> accountConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'server_health_view',
    buildJson: randomServerHealthJson,
    decode: ServerHealthView.fromJson,
  ),
  EncodableRow(
    typeName: 'pending_join',
    buildJson: randomPendingJoinJson,
    decode: PendingJoin.fromJson,
  ),
  EncodableRow(
    typeName: 'peer_announcement',
    buildJson: randomPeerAnnouncementJson,
    decode: PeerAnnouncement.fromJson,
  ),
  EncodableRow(
    typeName: 'status_view',
    buildJson: randomStatusViewJson,
    decode: StatusView.fromJson,
  ),
  EncodableRow(
    typeName: 'agent_login_status_view',
    buildJson: randomAgentLoginStatusJson,
    decode: AgentLoginStatusView.fromJson,
  ),
  EncodableRow(
    typeName: 'joining_device',
    buildJson: randomJoiningDeviceJson,
    decode: JoiningDevice.fromJson,
  ),
  EncodableRow(
    typeName: 'pairing_request_screen',
    buildJson: randomPairingRequestScreenJson,
    decode: PairingRequestScreen.fromJson,
  ),
  joinStatusViewRow,
  EncodableRow(
    typeName: 'join_waiting',
    buildJson: randomJoinWaitingJson,
    decode: JoinStatusView.fromJson,
  ),
  EncodableRow(
    typeName: 'join_approved',
    buildJson: randomJoinApprovedJson,
    decode: JoinStatusView.fromJson,
  ),
  EncodableRow(
    typeName: 'join_rejected',
    buildJson: randomJoinRejectedJson,
    decode: JoinStatusView.fromJson,
  ),
  EncodableRow(
    typeName: 'join_expired',
    buildJson: randomJoinExpiredJson,
    decode: JoinStatusView.fromJson,
  ),
  EncodableRow(
    typeName: 'open_person_step',
    buildJson: randomOpenPersonStepJson,
    decode: OpenPersonStep.fromJson,
  ),
];

const EncodableRow joinStatusViewRow = EncodableRow(
  typeName: 'join_status_view',
  buildJson: randomJoinStatusJson,
  decode: JoinStatusView.fromJson,
);

const List<EncodableRow> accountEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'account_summary',
    buildJson: randomAccountSummaryJson,
    decode: AccountSummary.fromJson,
  ),
  EncodableRow(
    typeName: 'peer_address',
    buildJson: randomPeerAddressJson,
    decode: PeerAddress.fromJson,
  ),
  EncodableRow(
    typeName: 'agent_login_view',
    buildJson: randomAgentLoginJson,
    decode: AgentLoginView.fromJson,
  ),
];

Object? randomJoinWaitingJson(Random random) {
  return randomJsonOfKind<JoinWaiting>(
    random: random,
    buildJson: randomJoinStatusJson,
    decode: JoinStatusView.fromJson,
  );
}

Object? randomJoinApprovedJson(Random random) {
  return randomJsonOfKind<JoinApproved>(
    random: random,
    buildJson: randomJoinStatusJson,
    decode: JoinStatusView.fromJson,
  );
}

Object? randomJoinRejectedJson(Random random) {
  return randomJsonOfKind<JoinRejected>(
    random: random,
    buildJson: randomJoinStatusJson,
    decode: JoinStatusView.fromJson,
  );
}

Object? randomJoinExpiredJson(Random random) {
  return randomJsonOfKind<JoinExpired>(
    random: random,
    buildJson: randomJoinStatusJson,
    decode: JoinStatusView.fromJson,
  );
}
