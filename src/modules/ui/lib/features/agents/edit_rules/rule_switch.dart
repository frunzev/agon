import 'dart:async';

import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/material.dart';

class RuleSwitch extends StatelessWidget {
  const RuleSwitch({
    required this.rule,
    required this.semanticLabel,
    required this.ruleRepository,
    super.key,
  });

  final Rule rule;
  final String semanticLabel;
  final RuleRepository ruleRepository;

  @override
  Widget build(BuildContext context) {
    return SwitchToggle(
      semanticLabel: semanticLabel,
      value: rule.enabled,
      onChanged: (bool _) => unawaited(_switchRule(context)),
    );
  }

  Future<void> _switchRule(BuildContext context) async {
    await runShowingRefusal(
      context: context,
      title: rule.title,
      actionLabel: changeSettingLabel,
      action: () => rule.enabled
          ? ruleRepository.turnRuleOff(rule.id)
          : ruleRepository.turnRuleOn(rule.id),
    );
  }
}
