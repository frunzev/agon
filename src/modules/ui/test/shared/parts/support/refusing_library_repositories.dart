import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

import '../../../support/screens/forwarding_library_repositories.dart';

final class DeleteRefusingRuleRepository extends ForwardingRuleRepository {
  DeleteRefusingRuleRepository({required super.stored, required this.refusal});

  final String refusal;

  @override
  Future<void> deleteRule(RuleId ruleId) {
    return Future<void>.error(PeopleFacingRefusal(refusal));
  }
}
