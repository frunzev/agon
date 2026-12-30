import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

const String _sentenceEnd = '.';
const String _connectThenRetryText = 'Connect it once, then retry this run.';

class RunFailureBanner extends StatelessWidget {
  const RunFailureBanner({
    required this.failure,
    required this.deviceNames,
    required this.loginPointer,
    super.key,
  });

  final RunFailure failure;
  final DeviceNames deviceNames;
  final AgentLoginPointer? loginPointer;

  @override
  Widget build(BuildContext context) {
    final DeviceId? runner = failure.runner;
    final String? runnerName = runner == null
        ? null
        : deviceNames.describeDevice(runner);
    final AgentLoginPointer? pointer = loginPointer;
    if (pointer != null) {
      return NoticeBanner(
        tone: BannerTone.danger,
        icon: AppIconKind.alert,
        title: "Claude Code isn't logged in on $runnerName",
        body: <Widget>[
          Text(
            pointer.onConnect == null ? pointer.hint : _connectThenRetryText,
          ),
        ],
        actions: offerAgentLoginConnection(pointer),
      );
    }

    return NoticeBanner(
      tone: BannerTone.danger,
      icon: AppIconKind.alert,
      title: runnerName == null
          ? '${failure.stepName} failed'
          : '${failure.stepName} failed on $runnerName',
      body: <Widget>[Text(_describeFailure(runnerName))],
    );
  }

  String _endReason() {
    final String reason = capitalizeFirstLetter(failure.reason);
    return reason.endsWith(_sentenceEnd) ? reason : '$reason$_sentenceEnd';
  }

  String _describeFailure(String? runnerName) {
    final String reason = _endReason();
    if (runnerName == null || !failure.retryRunsOnSameRunner) {
      return reason;
    }
    return '$reason A retry runs on $runnerName too.';
  }
}
