import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_activity_line.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_answers.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_mentions.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_settings.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/desktop_question_card.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/wrap_with_last_at_end.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/message_box_room.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/chat/message_draft.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/chat/runner_select.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/context_chip.dart';
import 'package:flutter/widgets.dart';

const String _idleHint = 'Ask Agon to build, change or run something';
const String _answerHint = 'Or write your answer';

class AgonMessageBox extends StatelessWidget {
  const AgonMessageBox({
    required this.dependencies,
    required this.navigation,
    required this.settings,
    required this.files,
    required this.room,
    required this.contextChip,
    required this.placeSelect,
    required this.onSend,
    required this.onStop,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final AgonMessageSettings settings;
  final MessageFiles files;
  final MessageBoxRoom room;
  final ContextChip? contextChip;
  final Widget? placeSelect;
  final MessageSending onSend;
  final VoidCallback onStop;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable?>[
        dependencies.desktopGate?.control,
        navigation,
        settings,
        dependencies.agonRepository,
        dependencies.agonStage,
        dependencies.agentCatalogRepository,
        dependencies.runnerRepository,
        dependencies.deviceRepository,
        watchListedTasks(dependencies),
        dependencies.jobRepository,
        dependencies.projectRepository,
        dependencies.workflowRepository,
        dependencies.skillRepository,
        dependencies.ruleRepository,
      ]),
      builder: _buildBox,
    );
  }

  Widget _buildBox(BuildContext context, Widget? _) {
    final AgonChat? chat = dependencies.agonRepository.chat;
    final bool isWorking =
        chat?.turn == AgonTurn.working || dependencies.agonStage.isCarryingOut;
    final bool isAsked = listOpenAnswers(chat).isNotEmpty;
    final String idleHint = isAsked ? _answerHint : _idleHint;
    final DesktopControl? control = dependencies.desktopGate?.control;
    final DesktopQuestion? question = control?.openQuestion;

    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        if (control != null && question != null) ...<Widget>[
          DesktopQuestionCard(
            key: ObjectKey(question),
            control: control,
            question: question,
          ),
          const SizedBox(height: AppSpacing.space3),
        ] else
          AgonActivityLine(activity: dependencies.agonStage.activity),
        ChatComposer(
          agentName: productName,
          hint: isWorking ? null : idleHint,
          focusNode: navigation.agonMessageFocus,
          draft: navigation.agonDraft,
          contextRow: _buildContextRow(),
          settings: _buildSettings(),
          files: files,
          mentionable: listAgonMentions(dependencies),
          onSend: onSend,
          onStop: isWorking ? onStop : null,
          voice: dependencies.voice,
        ),
      ],
    );
  }

  Widget _buildContextRow() {
    final String shownPlace = describeShownPlace(
      navigation.currentRoute,
      dependencies,
    );

    return WrapWithLastAtEnd(
      spacing: AppSpacing.space1,
      runSpacing: AppSpacing.space1,
      children: <Widget>[
        contextChip ??
            ContextChip(icon: AppIconKind.eye, label: 'Agon sees $shownPlace'),
        ?placeSelect,
      ],
    );
  }

  List<Widget> _buildSettings() {
    final AgentCatalog catalog = dependencies.agentCatalogRepository.catalog;
    final AgentChoice? choice = settings.choice;
    if (choice == null) {
      return const <Widget>[];
    }

    final RunnerMenu runnerMenu = RunnerMenu(
      dependencies: dependencies,
      subscription: choice.subscription,
      switching: settings.continuedChat == null
          ? RunnerSwitching.possible
          : RunnerSwitching.needsNewChat,
    );
    return <Widget>[
      buildAgentSelect(
        choice: choice,
        catalog: catalog,
        runners: dependencies.runnerRepository.listRunners(),
        room: room,
        onChosen: _pickChoice,
      ),
      ...buildModelAndEffortSelects(
        choice: choice,
        offer: catalog.findOffer(choice.agent)!,
        room: room,
        onChosen: _pickChoice,
      ),
      runnerMenu.build(
        chosen: settings.runsOn,
        room: room,
        onChosen: settings.pickRunner,
      ),
    ];
  }

  void _pickChoice(AgentChoice picked) {
    unawaited(settings.pickChoice(picked));
  }
}
