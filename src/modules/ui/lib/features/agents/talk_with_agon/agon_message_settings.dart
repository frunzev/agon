import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:agent_orchestration/shared/data/rules/device_runners.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';
import 'package:flutter/foundation.dart';

final class AgonMessageSettings extends ChangeNotifier {
  AgonMessageSettings({required AppDependencies dependencies})
    : _dependencies = dependencies;

  final AppDependencies _dependencies;
  AgentChoice? _pickedChoice;
  RunnerTarget _pickedRunner = const AnyFreeRunner();
  bool _isDisposed = false;

  AgentCatalog get _catalog => _dependencies.agentCatalogRepository.catalog;

  List<Runner> get _runners => _dependencies.runnerRepository.listRunners();

  AgentChoice? get choice {
    final AgentChoice? wanted =
        _pickedChoice ?? _dependencies.agonRepository.chat?.choice;
    final AgentOffer? offer = wanted == null
        ? null
        : _catalog.findOffer(wanted.agent);
    if (wanted == null || offer == null || _isRemoved(wanted.subscription)) {
      return findDefaultChoice(catalog: _catalog, runners: _runners);
    }
    return fitChoiceToOffer(wanted, offer);
  }

  AgonChat? get continuedChat {
    final AgonChat? chat = _dependencies.agonRepository.chat;
    final AgentSubscription? chatAgent = chat?.choice?.subscription;
    final bool startsAnew =
        chatAgent != null && chatAgent != choice?.subscription;
    return startsAnew ? null : chat;
  }

  RunnerTarget get runsOn {
    final AgonChat? chat = continuedChat;
    if (chat == null) {
      return _pickedRunner;
    }
    return chat.runsOn ?? const AnyFreeRunner();
  }

  Future<void> restoreChoice() async {
    final AgentChoice? stored = await _dependencies.agentChoiceStore
        .readChoice();
    if (stored == null || _pickedChoice != null || _isDisposed) {
      return;
    }
    _pickedChoice = stored;
    notifyListeners();
  }

  Future<void> pickChoice(AgentChoice picked) async {
    _pickedChoice = picked;
    if (_lacksAgent(_pickedRunner, picked.subscription)) {
      _pickedRunner = const AnyFreeRunner();
    }
    notifyListeners();
    await _dependencies.agentChoiceStore.saveChoice(picked);
  }

  void pickRunner(RunnerTarget picked) {
    _pickedRunner = picked;
    notifyListeners();
  }

  @override
  void dispose() {
    _isDisposed = true;
    super.dispose();
  }

  bool _isRemoved(AgentSubscription wanted) {
    final AgentStanding standing = findAgentStanding(
      subscription: wanted,
      runners: _runners,
    );
    return standing == AgentStanding.notAdded;
  }

  bool _lacksAgent(RunnerTarget target, AgentSubscription subscription) {
    if (target is! SpecificRunner) {
      return false;
    }
    final DeviceId deviceId = target.deviceId;
    final Runner? runner = findDeviceRunner(
      runners: _runners,
      deviceId: deviceId,
    );
    return runner != null &&
        findAgentStanding(
              subscription: subscription,
              runners: <Runner>[runner],
            ) ==
            AgentStanding.notAdded;
  }
}
