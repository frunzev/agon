import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

Matcher refusesWith(String problem) {
  return throwsA(
    isA<PeopleFacingRefusal>().having(
      (PeopleFacingRefusal refusal) => refusal.message,
      'message',
      startsWith(problem),
    ),
  );
}
