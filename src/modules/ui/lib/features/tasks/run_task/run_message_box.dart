import 'dart:async';

import 'package:agent_orchestration/features/tasks/run_task/message_steps.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_choices.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/composer_hint.dart';
import 'package:agent_orchestration/shared/chat/message_box_note.dart';
import 'package:agent_orchestration/shared/chat/message_box_room.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/chat/message_draft.dart';
import 'package:agent_orchestration/shared/chat/run_draft.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/turn_choice.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_parts.dart';
import 'package:flutter/widgets.dart';

const String stepMenuLabel = 'Agent of this task';
const String answerHint = 'Write your answer';

class RunMessageBox extends StatefulWidget {
  const RunMessageBox({
    required this.run,
    required this.task,
    required this.workflow,
    required this.shownStep,
    required this.onAnswer,
    required this.dependencies,
    required this.draft,
    required this.onStepChosen,
    required this.onAgonChosen,
    super.key,
  });

  final Run run;
  final Task task;
  final Workflow? workflow;
  final RunStep shownStep;
  final MessageSending? onAnswer;
  final AppDependencies dependencies;
  final RunDraft draft;
  final ValueChanged<String> onStepChosen;
  final VoidCallback onAgonChosen;

  @override
  State<RunMessageBox> createState() => _RunMessageBoxState();
}

class _RunMessageBoxState extends State<RunMessageBox> {
  AgentChoice? get _pickedChoice {
    final PickedChoice? picked = widget.draft.picked;
    final bool isForThisReader =
        picked != null &&
        (picked.stepName == _findRecipient().name ||
            _listOtherAgents().contains(picked.choice.subscription));
    return isForThisReader ? picked.choice : null;
  }

  @override
  Widget build(BuildContext context) {
    final RunStep recipient = _findRecipient();
    final DateTime? linkLostAt = widget.dependencies.chatRepository
        .findConversation(widget.run.id)
        .linkLostAt;

    final AgentSubscription? newAgent = _findNewAgent();

    return ChatComposer(
      agentName: newAgent?.label ?? recipient.name,
      hint: _describeHint(recipient),
      notes: <Widget>[
        if (widget.onAnswer == null && widget.shownStep.name != recipient.name)
          MessageBoxNote(
            icon: AppIconKind.send,
            text: describeMessageReader(recipient.name),
          ),
        if (newAgent != null)
          MessageBoxNote(
            icon: AppIconKind.send,
            text: describeTakeover(newAgent.label),
          ),
        if (linkLostAt != null)
          MessageBoxNote(
            icon: AppIconKind.retry,
            text: describeLostLink(linkLostAt),
          ),
      ],
      draft: widget.draft.message,
      files: widget.draft.files,
      settings: _buildSettings(context, recipient),
      onSend: widget.onAnswer ?? _sendMessage,
      slashCommands: widget.onAnswer == null
          ? recipient.slashCommands
          : const <String>[],
      onStop: isRunActive(widget.run) ? () => unawaited(_stop()) : null,
    );
  }

  List<AgentSubscription> _listOtherAgents() {
    if (widget.onAnswer != null) {
      return const <AgentSubscription>[];
    }
    final AppDependencies dependencies = widget.dependencies;
    return listOtherAgents(
      task: widget.task,
      step: widget.shownStep,
      catalog: dependencies.agentCatalogRepository.catalog,
      runners: dependencies.runnerRepository.listRunners(),
    );
  }

  AgentSubscription? _findNewAgent() {
    final AgentSubscription? picked = _pickedChoice?.subscription;
    return _listOtherAgents().contains(picked) ? picked : null;
  }

  MessageReader _findReader() {
    return findMessageReader(
      run: widget.run,
      shownStep: widget.shownStep,
      now: widget.dependencies.clock.now(),
    );
  }

  RunStep _findRecipient() => _findReader().step;

  String? _describeHint(RunStep recipient) {
    if (widget.onAnswer != null) {
      return answerHint;
    }
    if (widget.run.status == RunStatus.failed) {
      return 'Tell ${recipient.name} what to do differently to start it again';
    }
    if (recipient.status == StepStatus.running) {
      return null;
    }
    return describeIdleAgentHint(recipient.name);
  }

  List<Widget> _buildSettings(BuildContext context, RunStep recipient) {
    final MessageBoxRoom room = LayoutSize.of(context).isCompact
        ? MessageBoxRoom.phone
        : MessageBoxRoom.wide;
    return <Widget>[
      _buildStepSelect(room),
      ..._buildChoiceSelects(room, recipient),
    ];
  }

  Widget _buildStepSelect(MessageBoxRoom room) {
    final AppDependencies dependencies = widget.dependencies;
    final AgentSubscription? newAgent = _findNewAgent();
    final AgentChoice? choice = newAgent == null
        ? findStepChoice(
            step: widget.shownStep,
            doer: widget.task.doer,
            workflow: widget.workflow,
          )
        : _pickedChoice;
    return SelectField<String>.quiet(
      menuLabel: stepMenuLabel,
      leading: choice == null ? null : buildAgentMonogram(choice.agent),
      parts: choice == null ? SelectParts.whole : room.nameParts,
      value: newAgent?.label ?? widget.shownStep.name,
      entries: listStepEntries(
        run: widget.run,
        task: widget.task,
        workflow: widget.workflow,
        otherAgents: _listOtherAgents(),
        deviceNames: DeviceNames(dependencies.deviceRepository.listDevices()),
        now: dependencies.clock.now(),
      ),
      onChanged: _chooseRecipient,
    );
  }

  void _chooseRecipient(String recipient) {
    if (recipient == agonRecipient) {
      widget.onAgonChosen();
      return;
    }
    for (final AgentSubscription agent in _listOtherAgents()) {
      if (agent.label == recipient) {
        _pickNewAgent(agent);
        return;
      }
    }
    if (_findNewAgent() != null) {
      setState(() => widget.draft.picked = null);
    }
    widget.onStepChosen(recipient);
  }

  void _pickNewAgent(AgentSubscription agent) {
    _pickChoice(
      switchAgent(
        choice: AgentChoice(agent: agent.agent),
        subscription: agent,
        catalog: widget.dependencies.agentCatalogRepository.catalog,
      ),
    );
  }

  List<Widget> _buildChoiceSelects(MessageBoxRoom room, RunStep recipient) {
    final AgentChoice? stepChoice = findStepChoice(
      step: recipient,
      doer: widget.task.doer,
      workflow: widget.workflow,
    );
    if (stepChoice == null) {
      return const <Widget>[];
    }
    final AgentChoice? pickedChoice = _pickedChoice;
    final AgentCatalog catalog =
        widget.dependencies.agentCatalogRepository.catalog;
    final AgentOffer? offer = catalog.findOffer(
      (pickedChoice ?? stepChoice).agent,
    );
    if (offer == null) {
      return const <Widget>[];
    }

    final AgentChoice turnChoice = findTurnChoice(
      stepChoice: stepChoice,
      messages: widget.dependencies.chatRepository
          .findConversation(widget.run.id)
          .messages,
    );
    return buildModelAndEffortSelects(
      choice: fitChoiceToOffer(pickedChoice ?? turnChoice, offer),
      offer: offer,
      room: room,
      onChosen: _pickChoice,
    );
  }

  void _pickChoice(AgentChoice picked) {
    final String stepName = _findRecipient().name;
    setState(() {
      widget.draft.picked = (stepName: stepName, choice: picked);
    });
  }

  Future<SubmitRefusal?> _sendMessage(String text) async {
    final MessageReader reader = _findReader();
    final SubmitRefusal? refusal = await catchRefusal(
      actionLabel: sendMessageLabel,
      action: () => widget.dependencies.chatRepository.sendMessage(
        widget.run.id,
        text,
        choice: _pickedChoice,
        forStep: _findNewAgent() == null ? reader.name : null,
      ),
    );
    if (refusal == null) {
      widget.draft.picked = null;
      if (mounted) {
        widget.onStepChosen(reader.step.name);
      }
    }
    return refusal;
  }

  Future<void> _stop() {
    return runShowingRefusal(
      context: context,
      title: widget.task.title,
      actionLabel: stopAgentLabel,
      action: () =>
          widget.dependencies.taskRepository.cancelRun(widget.run.id),
    );
  }
}
