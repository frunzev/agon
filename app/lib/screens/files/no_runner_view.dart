import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/repository_files.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/files/no_runner_text.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/empty_state_frame.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

const String tryAgainLabel = 'Try again';
const String seeRunnersLabel = 'See runners';

class NoRunnerView extends StatelessWidget {
  const NoRunnerView({
    required this.holders,
    required this.repositoryPath,
    required this.now,
    required this.onTryAgain,
    required this.onSeeRunners,
    super.key,
  });

  final List<RepositoryHolder> holders;
  final String repositoryPath;
  final DateTime now;
  final VoidCallback onTryAgain;
  final VoidCallback? onSeeRunners;

  @override
  Widget build(BuildContext context) {
    return EmptyStateFrame(
      title: describeNoRunnerTitle(repositoryPath),
      children: <Widget>[
        MixedText(
          describeNoRunnerExplanation(
            holders: holders,
            repositoryPath: repositoryPath,
            now: now,
          ),
        ),
        Text(
          describeNoRunnerAdvice(
            holderCount: holders.length,
            repositoryPath: repositoryPath,
          ),
          style: context.textStyles.body.copyWith(
            color: context.colors.inkMuted,
          ),
        ),
        Wrap(
          spacing: AppSpacing.space2,
          runSpacing: AppSpacing.space2,
          children: <Widget>[
            AppButton.secondary(
              label: tryAgainLabel,
              icon: AppIconKind.retry,
              onPressed: onTryAgain,
            ),
            if (onSeeRunners != null)
              AppButton.secondary(
                label: seeRunnersLabel,
                onPressed: onSeeRunners,
              ),
          ],
        ),
      ],
    );
  }
}
