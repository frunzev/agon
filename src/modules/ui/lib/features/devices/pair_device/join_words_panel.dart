import 'package:agent_orchestration/features/devices/pair_device/fingerprint_words.dart';
import 'package:agent_orchestration/features/devices/pair_device/setup_panel.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart';

const String wordsQuestionTitle = 'Do the words match?';
const String wordsMatchLabel = 'They match';
const String wordsDifferLabel = 'They differ';
const String _compareWordsText =
    'Your other device shows four words. Compare them with these, in this '
    'order.';

class JoinWordsPanel extends StatelessWidget {
  const JoinWordsPanel({
    required this.waitingJoin,
    required this.deviceKind,
    required this.onAnswer,
    super.key,
  });

  final WaitingJoin waitingJoin;
  final String deviceKind;
  final ValueChanged<JoinWordsAnswer> onAnswer;

  @override
  Widget build(BuildContext context) {
    return SetupPanel(
      step: 'Step 2 of 2',
      title: wordsQuestionTitle,
      children: <Widget>[
        Text(_compareWordsText, style: context.textStyles.bodyMuted),
        FingerprintWords(words: waitingJoin.fingerprintWords),
        SetupActions(children: _buildAnswers()),
        Text(_describeNextStep(), style: context.textStyles.smallMuted),
      ],
    );
  }

  List<Widget> _buildAnswers() {
    final AppButton match = AppButton.primary(
      label: wordsMatchLabel,
      onPressed: () => onAnswer(JoinWordsAnswer.match),
    );
    final AppButton differ = AppButton.secondary(
      label: wordsDifferLabel,
      onPressed: () => onAnswer(JoinWordsAnswer.differ),
    );
    return switch (waitingJoin.wordsAnswer) {
      null => <Widget>[match, differ],
      JoinWordsAnswer.match => <Widget>[differ],
      JoinWordsAnswer.differ => const <Widget>[],
    };
  }

  String _describeNextStep() {
    return switch (waitingJoin.wordsAnswer) {
      null =>
        'This $deviceKind is paired only when you say here that they match '
            'and approve it on your other device.',
      JoinWordsAnswer.match =>
        'Approve this $deviceKind on your other device to finish.',
      JoinWordsAnswer.differ => 'Stopping. This $deviceKind is not paired.',
    };
  }
}
