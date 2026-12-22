import 'package:agent_orchestration/bridge/node/node_start_configuration.dart';

final class DisabledPeerRelay implements PeerRelayChoice {
  const DisabledPeerRelay();

  static const String wireName = 'disabled';

  @override
  Object? toJson() => wireName;
}

const List<PeerRelayChoice> peerRelayChoices = <PeerRelayChoice>[
  DefaultPeerRelay(),
  DisabledPeerRelay(),
];
