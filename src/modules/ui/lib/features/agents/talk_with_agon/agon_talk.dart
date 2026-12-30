import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_settings.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter/widgets.dart';

final class AgonTalk {
  const AgonTalk({
    required this.dependencies,
    required this.navigation,
    required this.session,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final AgonSession session;

  Future<SubmitRefusal?> send(String text) {
    return catchRefusal(
      actionLabel: sendMessageLabel,
      action: () => _sendToAgon(text),
    );
  }

  Future<ActionOutcome> sendIdea(BuildContext context, String idea) {
    return runShowingRefusal(
      context: context,
      title: productName,
      actionLabel: sendMessageLabel,
      action: () => _sendToAgon(idea),
    );
  }

  Future<ActionOutcome> stop(BuildContext context) {
    return runShowingRefusal(
      context: context,
      title: productName,
      actionLabel: stopAgentLabel,
      action: session.stop,
    );
  }

  Future<ActionOutcome> openItem(BuildContext context, AgonItem chosenItem) {
    return runShowingRefusal(
      context: context,
      title: chosenItem.title,
      actionLabel: 'Open',
      action: () async => openAgonItem(
        item: findAgonItem(
          kind: chosenItem.kind,
          id: chosenItem.id,
          dependencies: dependencies,
        ),
        dependencies: dependencies,
        navigation: navigation,
      ),
    );
  }

  Future<void> _sendToAgon(String text) {
    final AgonMessageSettings settings = session.messageSettings;
    navigation.openAgon();
    return session.sendUserMessage(
      text,
      navigation: navigation,
      choice: settings.choice,
      runnerOfNewChat: settings.runsOn,
    );
  }
}
