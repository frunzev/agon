import 'dart:async';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/growing_delay.dart';
import 'package:agent_orchestration/shared/bridge/node/node_change_feed.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

const int _sequenceBeforeAnyChange = 0;

typedef AppServerRecheck = Future<void> Function();

final class NodeSynchronization {
  NodeSynchronization({
    required NodeCommandChannel channel,
    required List<NodeSynchronized> repositoriesInLoadOrder,
    required Duration retryDelay,
    required AppServerRecheck recheckAppServer,
  }) : _channel = channel,
       _repositories = List<NodeSynchronized>.unmodifiable(
         repositoriesInLoadOrder,
       ),
       _retryDelay = retryDelay,
       _resubscribeDelay = GrowingDelay(longest: retryDelay),
       _recheckAppServer = recheckAppServer;

  final NodeCommandChannel _channel;
  final List<NodeSynchronized> _repositories;
  final Duration _retryDelay;
  final GrowingDelay _resubscribeDelay;
  final AppServerRecheck _recheckAppServer;
  StreamSubscription<void>? _changeSubscription;
  Timer? _pendingResubscription;
  Timer? _pendingLoad;
  int _lifecycleRequestCount = 0;
  int _lastKnownSequence = _sequenceBeforeAnyChange;

  Future<void> start() async {
    _lifecycleRequestCount += 1;
    final int thisStartRequest = _lifecycleRequestCount;
    await _stopFollowingChanges();

    final node.EventsResponse latest = await executeNodeCommand(
      _channel,
      PollEventsCommand(after: _sequenceBeforeAnyChange),
    );
    await _loadInOrder();

    final bool isSuperseded = thisStartRequest != _lifecycleRequestCount;
    if (isSuperseded) {
      return;
    }

    _lastKnownSequence = latest.latestSequence;
    _followChanges();
  }

  Future<void> stop() async {
    _lifecycleRequestCount += 1;
    await _stopFollowingChanges();
  }

  Future<void> _loadInOrder() async {
    for (final NodeSynchronized repository in _repositories) {
      try {
        await repository.load();
      } on FormatException catch (problem, stackTrace) {
        logNodeSynchronizationProblem(problem, stackTrace);
      }
    }
  }

  Future<void> _stopFollowingChanges() async {
    _pendingResubscription?.cancel();
    _pendingLoad?.cancel();
    final Future<void>? cancelling = _changeSubscription?.cancel();
    _changeSubscription = null;
    await cancelling;
  }

  void _followChanges() {
    final NodeChangeFeed feed = NodeChangeFeed(
      channel: _channel,
      retryDelay: _retryDelay,
      onRecovered: _catchUp,
      onPolled: _resubscribeDelay.startOver,
    );
    _changeSubscription = feed
        .watchChanges(afterSequence: _lastKnownSequence)
        .asyncMap(_applyChange)
        .listen(
          null,
          onError: _handleFeedProblem,
          onDone: _followChangesAfterBackoff,
        );
  }

  void _followChangesAfterBackoff() {
    final Duration delay = _resubscribeDelay.takeNext();
    _pendingResubscription = Timer(delay, _followChanges);
  }

  Future<void> _applyChange(node.ChangeNotification notification) async {
    _lastKnownSequence = notification.sequence;

    try {
      await Future.wait(<Future<void>>[
        for (final NodeSynchronized repository in _repositories)
          repository.applyChange(notification.topic),
      ]);
    } on Object {
      _loadEverythingLater();
      rethrow;
    }
  }

  void _catchUp() {
    _recheckAppServerInBackground();
    unawaited(_loadEverything());
  }

  Future<void> _loadEverything() async {
    try {
      await _loadInOrder();
    } on Object catch (problem, stackTrace) {
      logNodeSynchronizationProblem(problem, stackTrace);
      _loadEverythingLater();
    }
  }

  void _loadEverythingLater() {
    final bool isFollowing = _changeSubscription != null;
    final bool isPlanned = _pendingLoad?.isActive ?? false;
    if (isFollowing && !isPlanned) {
      _pendingLoad = Timer(_retryDelay, _loadEverything);
    }
  }

  void _handleFeedProblem(Object problem, StackTrace stackTrace) {
    logNodeSynchronizationProblem(problem, stackTrace);
    _recheckAppServerInBackground();
  }

  void _recheckAppServerInBackground() {
    startBackgroundNodeWork(_recheckAppServer);
  }
}
