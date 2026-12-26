import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/offered_choice.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/run_step_agents.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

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
            _describeModel(),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ),
      ],
    );
  }

  String _describeModel() {
    final AgentOffer? offer = catalog.findOffer(choice.agent);
    if (offer == null) {
      return choice.agent.label;
    }

    final String? modelIdentifier = fitChoiceToOffer(choice, offer).model;
    for (final AgentModel model in offer.models) {
      if (model.identifier == modelIdentifier) {
        return model.name;
      }
    }
    return offer.name;
  }
}
