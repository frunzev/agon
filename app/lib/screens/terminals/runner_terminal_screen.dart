import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner_terminal.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/terminal_repository.dart';
import 'package:agent_orchestration/screens/terminals/terminal_panel.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/theme/page_metrics.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const String _pageTitle = 'Terminal';

class RunnerTerminalScreen extends StatelessWidget {
  const RunnerTerminalScreen({
    required this.runnerId,
    required this.terminalRepository,
    required this.deviceRepository,
    required this.navigation,
    super.key,
  });

  final DeviceId runnerId;
  final TerminalRepository terminalRepository;
  final DeviceRepository deviceRepository;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    final String runnerName = deviceRepository.findDevice(runnerId).name;
    return Padding(
      padding: pagePaddingFor(LayoutSize.of(context)),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: pageGap,
        children: <Widget>[
          PageHeader(
            title: _pageTitle,
            backLink: BackLink(label: runnerName, onPressed: _returnToRunner),
          ),
          Expanded(
            child: TerminalPanel(
              repository: terminalRepository,
              place: TerminalPlace.homeOf(runnerId),
              runnerName: runnerName,
              onClosed: _returnToRunner,
            ),
          ),
        ],
      ),
    );
  }

  void _returnToRunner() {
    navigation.returnTo(RunnerDetailRoute(runnerId));
  }
}
