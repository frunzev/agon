import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_app_server_refusals.dart';

Matcher matchesRandomRefusal(RandomRefusal refusal) {
  return isA<AppServerRefusal>()
      .having(
        (AppServerRefusal shown) => shown.status,
        'status',
        refusal.status,
      )
      .having(
        (AppServerRefusal shown) => shown.message,
        'reason',
        refusal.reason,
      );
}
