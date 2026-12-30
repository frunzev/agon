import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart';

import 'feed_poll_transport.dart';

const int randomFeedStartSequence = 1;

typedef RandomFeedTransport = ({
  RandomFeedPolls polls,
  FeedPollTransport transport,
});

typedef WatchedRandomFeed = ({
  RandomFeedPolls polls,
  FeedPollTransport transport,
  StreamSubscription<ChangeNotification> subscription,
});

RandomFeedTransport buildRandomFeedTransport(
  Random random,
  List<FeedPollKind> kinds,
) {
  final RandomFeedPolls polls = RandomFeedPolls(
    random: random,
    kinds: kinds,
    latestSequence: randomFeedStartSequence,
  );
  final FeedPollTransport transport = FeedPollTransport(answer: polls.answer);
  return (polls: polls, transport: transport);
}

Stream<ChangeNotification> watchFromRandomFeedStart(
  FeedPollTransport transport,
) {
  return buildZeroRetryFeed(
    transport,
    onRecovered: ignoreFeedRecovery,
  ).watchChanges(afterSequence: randomFeedStartSequence);
}

WatchedRandomFeed watchRandomFeed(Random random) {
  final RandomFeedTransport built = buildRandomFeedTransport(
    random,
    FeedPollKind.values,
  );
  final Stream<ChangeNotification> changes = watchFromRandomFeedStart(
    built.transport,
  );
  return (
    polls: built.polls,
    transport: built.transport,
    subscription: changes.listen(null, onError: ignoreFeedProblem),
  );
}
