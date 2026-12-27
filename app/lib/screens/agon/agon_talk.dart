import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/agon/agon_message_settings.dart';
import 'package:agent_orchestration/agon/agon_session.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/submit_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/widgets/forms/composer_button.dart';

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
