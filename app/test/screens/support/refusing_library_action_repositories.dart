import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import 'forwarding_library_repositories.dart';
import 'forwarding_workflow_repository.dart';
import 'planned_refusal.dart';

final class RefusingSkillRepository extends ForwardingSkillRepository {
  RefusingSkillRepository({required super.stored, required this.refusal});

  final PlannedRefusal refusal;

  @override
  Future<Skill> createSkill(SkillDraft draft) {
    return refusal.refuseOr(() => stored.createSkill(draft));
  }

  @override
  Future<Skill> updateSkill(SkillId skillId, SkillDraft draft) {
    return refusal.refuseOr(() => stored.updateSkill(skillId, draft));
  }

  @override
  Future<Skill> undoLatestAgentChange(SkillId skillId) {
    return refusal.refuseOr(() => stored.undoLatestAgentChange(skillId));
  }
}

final class RefusingRuleRepository extends ForwardingRuleRepository {
  RefusingRuleRepository({required super.stored, required this.refusal});

  final PlannedRefusal refusal;

  @override
  Future<Rule> createRule(RuleDraft draft) {
    return refusal.refuseOr(() => stored.createRule(draft));
  }

  @override
  Future<Rule> updateRule(RuleId ruleId, RuleDraft draft) {
    return refusal.refuseOr(() => stored.updateRule(ruleId, draft));
  }

  @override
  Future<Rule> turnRuleOn(RuleId ruleId) {
    return refusal.refuseOr(() => stored.turnRuleOn(ruleId));
  }

  @override
  Future<Rule> turnRuleOff(RuleId ruleId) {
    return refusal.refuseOr(() => stored.turnRuleOff(ruleId));
  }
}

final class RefusingWorkflowRepository extends ForwardingWorkflowRepository {
  RefusingWorkflowRepository({required super.stored, required this.refusal});

  final PlannedRefusal refusal;

  @override
  Future<Workflow> saveWorkflow(Workflow workflow) {
    return refusal.refuseOr(() => stored.saveWorkflow(workflow));
  }

  @override
  Future<Workflow> signWorkflow(WorkflowId workflowId) {
    return refusal.refuseOr(() => stored.signWorkflow(workflowId));
  }

  @override
  Future<Workflow> discardChange(WorkflowId workflowId) {
    return refusal.refuseOr(() => stored.discardChange(workflowId));
  }

  @override
  Future<Workflow> fillAgentSettings(
    WorkflowId workflowId,
    WorkflowAgentId agentId,
  ) {
    return refusal.refuseOr(
      () => stored.fillAgentSettings(workflowId, agentId),
    );
  }
}
