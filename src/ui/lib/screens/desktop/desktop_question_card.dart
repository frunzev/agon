import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/desktop/desktop_question.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/chat/decision_card.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String approveStepLabel = 'Approve';
const String denyStepLabel = 'Deny';
const String _waitingText = 'Agon waits for your answer';
const double _detailMaximumHeight = 160;

class DesktopQuestionCard extends StatelessWidget {
  const DesktopQuestionCard({
    required this.control,
    required this.question,
    super.key,
  });

  final DesktopControl control;
  final DesktopQuestion question;

  @override
  Widget build(BuildContext context) {
    return DecisionCard(
      icon: AppIconKind.approval,
      title: question.title,
      announcement: _waitingText,
      content: ConstrainedBox(
        constraints: const BoxConstraints(maxHeight: _detailMaximumHeight),
        child: SingleChildScrollView(child: Text(question.detail)),
      ),
      buttons: <Widget>[
        AppButton.primary(
          label: approveStepLabel,
          onPressed: () => control.approve(question),
        ),
        AppButton.secondary(
          label: denyStepLabel,
          onPressed: () => control.deny(question),
        ),
      ],
      note: null,
    );
  }
}
