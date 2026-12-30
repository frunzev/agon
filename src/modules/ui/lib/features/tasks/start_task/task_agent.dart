import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_agents.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/presentation/agent_choice_text.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

const int _mostNameLines = 2;

AgentChoice? findTaskAgent({
  required ListedTask listed,
  required List<Workflow> workflows,
}) {
  final TaskDoer doer = listed.task.doer;
  if (doer is OneAgentDoer) {
    return doer.choice;
  }

  final Workflow? workflow = findWorkflowForDoer(doer, workflows);
  final Run? run = listed.latestRun;
  if (run == null) {
    return workflow?.agents.firstOrNull?.choice;
  }
  return findRunStepAgent(
    step: findCurrentStep(run),
    workflow: workflow,
  )?.choice;
}

class TaskAgentLabel extends StatelessWidget {
  const TaskAgentLabel({
    required this.choice,
    required this.catalog,
    super.key,
  });

  final AgentChoice choice;
  final AgentCatalog catalog;

  @override
  Widget build(BuildContext context) {
    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        buildAgentMonogram(choice.agent),
        Flexible(
          child: Text(
            _describeAgent(),
            maxLines: _mostNameLines,
            overflow: TextOverflow.ellipsis,
          ),
        ),
      ],
    );
  }

  String _describeAgent() {
    final String subscriptionName = choice.subscription.label;
    final String? modelName = _findModelName();
    if (modelName == null) {
      return subscriptionName;
    }
    if (choice.subscription.isFirst) {
      return modelName;
    }
    return '$subscriptionName$agentPartSeparator$modelName';
  }

  String? _findModelName() {
    final AgentOffer? offer = catalog.findOffer(choice.agent);
    if (offer == null) {
      return null;
    }

    final String? modelIdentifier = fitChoiceToOffer(choice, offer).model;
    for (final AgentModel model in offer.models) {
      if (model.identifier == modelIdentifier) {
        return model.name;
      }
    }
    return null;
  }
}
