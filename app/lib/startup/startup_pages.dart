import 'package:flutter/material.dart';

import 'package:agent_orchestration/presentation/runner_text.dart';
import 'package:agent_orchestration/startup/set_up_again_button.dart';
import 'package:agent_orchestration/startup/startup_choices.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';

const String retryStartupLabel = 'Try again';
const String silentServerTitle = 'The app server does not answer';
const String _silentServerMessage =
    'The computer it runs on may be off or offline. Check it, then try again.';
const String _startingText = 'Starting this device…';
const String _problemTitle = 'This device could not start';

class StartupWaitingPage extends StatelessWidget {
  const StartupWaitingPage({super.key});

  @override
  Widget build(BuildContext context) {
    return const Scaffold(body: Center(child: Text(_startingText)));
  }
}

class StartupChoicePage extends StatelessWidget {
  const StartupChoicePage({
    required this.title,
    required this.message,
    required this.choices,
    super.key,
  });

  final String title;
  final String message;
  final List<Widget> choices;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: AppPage(
        children: <Widget>[
          EmptyState(
            title: title,
            message: message,
            action: StartupChoices(choices: choices),
          ),
        ],
      ),
    );
  }
}

class SilentServerPage extends StatelessWidget {
  const SilentServerPage({required this.onRetry, super.key});

  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    return StartupChoicePage(
      title: silentServerTitle,
      message: '$_silentServerMessage $serverNetworkHint',
      choices: <Widget>[
        AppButton.primary(label: retryStartupLabel, onPressed: onRetry),
      ],
    );
  }
}

class StartupProblemPage extends StatelessWidget {
  const StartupProblemPage({
    required this.problem,
    required this.onRetry,
    required this.onSetUpAgain,
    super.key,
  });

  final String problem;
  final VoidCallback onRetry;
  final VoidCallback? onSetUpAgain;

  @override
  Widget build(BuildContext context) {
    return StartupChoicePage(
      title: _problemTitle,
      message: problem,
      choices: _buildActions(),
    );
  }

  List<Widget> _buildActions() {
    final List<Widget> actions = <Widget>[
      AppButton.primary(label: retryStartupLabel, onPressed: onRetry),
    ];
    final VoidCallback? setUpAgain = onSetUpAgain;
    if (setUpAgain != null) {
      actions.add(SetUpAgainButton(onConfirmed: setUpAgain));
    }
    return actions;
  }
}
