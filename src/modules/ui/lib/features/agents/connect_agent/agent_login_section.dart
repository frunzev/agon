import 'dart:async';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_terminal.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/agents/connect_agent/api_key_form.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed/background_node_work.dart';
import 'package:agent_orchestration/shared/data/node_backed/node_synchronization_logging.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const AgentLoginStatus _unknownStatus = AgentLoginStatus(
  claudeLogin: AgentLoginState.unknown,
  containerCredential: null,
);

class AgentLoginSection extends StatefulWidget {
  const AgentLoginSection({
    required this.subscription,
    required this.place,
    required this.repository,
    super.key,
  });

  final AgentSubscription subscription;
  final AgentPlace place;
  final AgentLoginRepository repository;

  @override
  State<AgentLoginSection> createState() => _AgentLoginSectionState();
}

class _AgentLoginSectionState extends State<AgentLoginSection> {
  bool _isAskingForApiKey = false;
  bool _hasStatusCheckFailed = false;

  @override
  void initState() {
    super.initState();
    scheduleMicrotask(_checkStatus);
  }

  @override
  void dispose() {
    if (_findOwnTerminal() != null) {
      startBackgroundNodeWork(widget.repository.closeTerminal);
    }
    super.dispose();
  }

  Future<void> _checkStatus() async {
    try {
      await widget.repository.checkStatus();
    } on Object catch (problem, stackTrace) {
      if (describeProblemForPeople(problem) == null) {
        rethrow;
      }
      logNodeSynchronizationProblem(problem, stackTrace);
      if (mounted) {
        setState(() => _hasStatusCheckFailed = true);
      }
    }
  }

  AgentLoginStatus? _findShownStatus() {
    final AgentLoginStatus? status = widget.repository.findStatus();
    if (status == null && _hasStatusCheckFailed) {
      return _unknownStatus;
    }
    return status;
  }

  LoginTerminal? _findOwnTerminal() {
    return findLoginTerminal(
      repository: widget.repository,
      subscription: widget.subscription,
      place: widget.place,
    );
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.repository,
      builder: _buildSection,
    );
  }

  Widget _buildSection(BuildContext context, Widget? _) {
    final AgentLoginStatus? status = _findShownStatus();
    if (status == null) {
      return const SizedBox.shrink();
    }

    final AgentLoginDescription description = describeAgentLogin(
      subscription: widget.subscription,
      place: widget.place,
      status: status,
    );
    final LoginTerminal? terminal = _findOwnTerminal();
    final List<AgentLoginAction> actions = chooseAgentLoginActions(
      subscription: widget.subscription,
      place: widget.place,
      status: status,
    );

    return PageSection(
      title: describeAgentLoginTitle(
        subscription: widget.subscription,
        place: widget.place,
      ),
      actions: <Widget>[
        StatusLabel(
          text: description.statusText,
          tone: description.isReady ? StatusTone.normal : StatusTone.attention,
          icon: description.isReady ? AppIconKind.check : AppIconKind.alert,
        ),
      ],
      children: <Widget>[
        Text(description.detail, style: context.textStyles.bodyMuted),
        if (terminal != null)
          AgentLoginTerminal(terminal: terminal, repository: widget.repository)
        else if (_isAskingForApiKey)
          ApiKeyForm(
            onSave: (String apiKey) => _saveApiKey(context, apiKey),
            onCancel: _closeApiKeyForm,
          )
        else if (actions.isNotEmpty)
          Wrap(
            spacing: AppSpacing.space2,
            runSpacing: AppSpacing.space2,
            children: <Widget>[
              for (final AgentLoginAction action in actions)
                _buildActionButton(context, action),
            ],
          ),
      ],
    );
  }

  Widget _buildActionButton(BuildContext context, AgentLoginAction action) {
    final String label = describeAgentLoginAction(
      action,
      widget.subscription.agent,
    );
    return switch (action) {
      AgentLoginAction.logIn => AppButton.primary(
        label: label,
        onPressed: () => unawaited(_openTerminal(context, label)),
      ),
      AgentLoginAction.connect => AppButton.primary(
        label: label,
        icon: AppIconKind.terminal,
        onPressed: () => unawaited(_openTerminal(context, label)),
      ),
      AgentLoginAction.useApiKey => AppButton.secondary(
        label: label,
        onPressed: _openApiKeyForm,
      ),
      AgentLoginAction.disconnect => AppButton.secondary(
        label: label,
        onPressed: () => unawaited(_disconnect(context, label)),
      ),
    };
  }

  Future<ActionOutcome> _runLoginAction(
    BuildContext context, {
    required String actionLabel,
    required PersonAction action,
  }) {
    return runShowingRefusal(
      context: context,
      title: describeAgentLoginTitle(
        subscription: widget.subscription,
        place: widget.place,
      ),
      actionLabel: actionLabel,
      action: action,
    );
  }

  Future<void> _openTerminal(BuildContext context, String label) {
    return _runLoginAction(
      context,
      actionLabel: label,
      action: () => widget.repository.openTerminal(
        widget.subscription.agent,
        widget.place,
        subscriptionNumber: widget.subscription.number,
      ),
    );
  }

  Future<void> _disconnect(BuildContext context, String label) {
    return _runLoginAction(
      context,
      actionLabel: label,
      action: () => widget.repository.removeSubscription(
        widget.subscription,
        widget.place,
      ),
    );
  }

  void _openApiKeyForm() {
    setState(() => _isAskingForApiKey = true);
  }

  void _closeApiKeyForm() {
    setState(() => _isAskingForApiKey = false);
  }

  Future<void> _saveApiKey(BuildContext context, String apiKey) async {
    final ActionOutcome outcome = await _runLoginAction(
      context,
      actionLabel: saveKeyLabel,
      action: () => widget.repository.saveApiKey(apiKey),
    );
    if (outcome == ActionOutcome.done && mounted) {
      _closeApiKeyForm();
    }
  }
}
