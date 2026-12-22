import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';

import '../../support/forwarding_library_repositories.dart';

final class DeleteRefusingRuleRepository extends ForwardingRuleRepository {
  DeleteRefusingRuleRepository({required super.stored, required this.refusal});

  final String refusal;

  @override
  Future<void> deleteRule(RuleId ruleId) {
    return Future<void>.error(PeopleFacingRefusal(refusal));
  }
}

final class DeleteRefusingSkillRepository extends ForwardingSkillRepository {
  DeleteRefusingSkillRepository({
    required super.stored,
    required this.refusal,
  });

  final String refusal;

  @override
  Future<void> deleteSkill(SkillId skillId) {
    return Future<void>.error(PeopleFacingRefusal(refusal));
  }
}
