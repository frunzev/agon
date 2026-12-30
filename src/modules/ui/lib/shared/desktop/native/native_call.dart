import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter/services.dart';

const String _unexplainedProblem = 'This computer did not let Agon do this';

Future<Reply?> callNativeSide<Reply>(
  MethodChannel channel,
  String method, [
  Map<String, Object>? arguments,
]) async {
  try {
    return await channel.invokeMethod<Reply>(method, arguments);
  } on PlatformException catch (failure, stackTrace) {
    Error.throwWithStackTrace(
      PeopleFacingRefusal(failure.message ?? _unexplainedProblem),
      stackTrace,
    );
  }
}
