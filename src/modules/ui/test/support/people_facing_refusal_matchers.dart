import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

final Matcher throwsPeopleFacingRefusal = throwsA(isA<PeopleFacingRefusal>());
