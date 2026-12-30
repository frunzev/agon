import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';

final class NoRunner extends RunnerChoice {
  const NoRunner();

  static const String wireName = 'off';

  @override
  Object? toJson() => wireName;
}
