import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';

export 'package:agent_orchestration/shared/data/models/agent_subscription.dart';

const String _subscriptionField = 'subscription';

int readSubscriptionNumber(JsonObject fields) {
  return readOptionalField(
        fields,
        _subscriptionField,
        _decodeSubscriptionNumber,
      ) ??
      firstSubscriptionNumber;
}

JsonObject writeSubscriptionNumber(int number) {
  return <String, Object?>{
    if (number != firstSubscriptionNumber) _subscriptionField: number,
  };
}

int _decodeSubscriptionNumber(Object? json) {
  final int number = decodeCount(json);
  if (number < firstSubscriptionNumber) {
    throw FormatException('subscriptions count from 1, found $json');
  }
  return number;
}
