import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/job_repository.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';
import 'package:agent_orchestration/data/repository/skill_repository.dart';

abstract class ForwardingRuleRepository implements RuleRepository {
  ForwardingRuleRepository({required this.stored});

  final RuleRepository stored;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Rule> listRules() => stored.listRules();

  @override
  Rule findRule(RuleId ruleId) => stored.findRule(ruleId);

  @override
  Future<Rule> createRule(RuleDraft draft) => stored.createRule(draft);

  @override
  Future<Rule> updateRule(RuleId ruleId, RuleDraft draft) {
    return stored.updateRule(ruleId, draft);
  }

  @override
  Future<Rule> turnRuleOn(RuleId ruleId) => stored.turnRuleOn(ruleId);

  @override
  Future<Rule> turnRuleOff(RuleId ruleId) => stored.turnRuleOff(ruleId);

  @override
  Future<void> deleteRule(RuleId ruleId) => stored.deleteRule(ruleId);
}

abstract class ForwardingSkillRepository implements SkillRepository {
  ForwardingSkillRepository({required this.stored});

  final SkillRepository stored;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Skill> listSkills() => stored.listSkills();

  @override
  Skill findSkill(SkillId skillId) => stored.findSkill(skillId);

  @override
  Future<Skill> createSkill(SkillDraft draft) => stored.createSkill(draft);

  @override
  Future<Skill> updateSkill(SkillId skillId, SkillDraft draft) {
    return stored.updateSkill(skillId, draft);
  }

  @override
  Future<void> deleteSkill(SkillId skillId) => stored.deleteSkill(skillId);

  @override
  Future<Skill> undoLatestAgentChange(SkillId skillId) {
    return stored.undoLatestAgentChange(skillId);
  }
}

abstract class ForwardingJobRepository implements JobRepository {
  ForwardingJobRepository({required this.stored});

  final JobRepository stored;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Task> listJobs() => stored.listJobs();

  @override
  Task findJob(TaskId jobId) => stored.findJob(jobId);

  @override
  Future<Task> createJob(JobDraft draft) => stored.createJob(draft);

  @override
  Future<Task> updateJob(TaskId jobId, JobDraft draft) {
    return stored.updateJob(jobId, draft);
  }

  @override
  Future<void> deleteJob(TaskId jobId) => stored.deleteJob(jobId);
}
