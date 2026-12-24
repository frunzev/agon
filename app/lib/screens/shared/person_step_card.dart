import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/field_theme.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/forms/message_field.dart';
import 'package:agent_orchestration/widgets/gaps.dart';

const String whatCameInLabel = 'What came in';
const String writtenAnswerHint = 'Or write an answer';
const String writtenAnswerLabel = 'Your answer';
const String sendAnswerLabel = 'Send';
const String emptyAnswerProblem = 'Write an answer first';
const int _resultMaximumLines = 8;

String describeQuestionTitle(String stepName) => '$stepName asks you';

class PersonStepCard extends StatefulWidget {
  const PersonStepCard({
    required this.openStep,
    required this.incomingResults,
    required this.contextLine,
    required this.personStepRepository,
    super.key,
  });

  final OpenPersonStep openStep;
  final List<RunStep> incomingResults;
  final String? contextLine;
  final PersonStepRepository personStepRepository;

  @override
  State<PersonStepCard> createState() => _PersonStepCardState();
}

class _PersonStepCardState extends State<PersonStepCard> {
  final TextEditingController _answerController = TextEditingController();
  String? _problem;
  bool _isSending = false;

  @override
  void dispose() {
    _answerController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final OpenPersonStep openStep = widget.openStep;
    final String? problem = _problem;

    final AppColors colors = context.colors;
    final Widget card = Container(
      clipBehavior: Clip.antiAlias,
      constraints: const BoxConstraints(maxWidth: AppSizes.measure),
      decoration: BoxDecoration(
        color: colors.raised,
        border: Border.all(color: colors.line),
        borderRadius: BorderRadius.circular(AppRadii.panel),
      ),
      child: Container(
        padding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.space5,
          vertical: AppSpacing.space4,
        ),
        decoration: BoxDecoration(
          border: Border(
            left: BorderSide(color: colors.attention, width: AppBorders.route),
          ),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: spaceVertically(<Widget>[
            _buildHeading(context),
            Text(openStep.question, style: context.textStyles.body),
            ..._buildIncomingResults(),
            if (openStep.choices.isNotEmpty) _buildChoiceButtons(openStep),
            _buildWrittenAnswer(),
            if (problem != null)
              Text(
                problem,
                style: context.textStyles.small.copyWith(
                  color: context.colors.danger,
                ),
              ),
          ], AppSpacing.space4),
        ),
      ),
    );

    return Align(alignment: Alignment.centerLeft, child: card);
  }

  Widget _buildHeading(BuildContext context) {
    final String? contextLine = widget.contextLine;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Row(
          spacing: AppSpacing.space2,
          children: <Widget>[
            AppIcon(AppIconKind.person, color: context.colors.attention),
            Expanded(
              child: Text(
                describeQuestionTitle(widget.openStep.stepName),
                style: context.textStyles.bodyBold,
              ),
            ),
          ],
        ),
        if (contextLine != null)
          Text(contextLine, style: context.textStyles.smallMuted),
      ],
    );
  }

  List<Widget> _buildIncomingResults() {
    if (widget.incomingResults.isEmpty) {
      return const <Widget>[];
    }

    return <Widget>[
      Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpacing.space1,
        children: <Widget>[
          Text(
            whatCameInLabel,
            style: context.textStyles.smallMuted.copyWith(
              fontWeight: AppFontWeights.bold,
            ),
          ),
          for (final RunStep step in widget.incomingResults) ...<Widget>[
            Text(
              step.name,
              style: context.textStyles.small.merge(AppTextStyles.monospace),
            ),
            Text(
              step.result ?? '',
              style: context.textStyles.bodyMuted,
              maxLines: _resultMaximumLines,
              overflow: TextOverflow.ellipsis,
            ),
          ],
        ],
      ),
    ];
  }

  Widget _buildChoiceButtons(OpenPersonStep openStep) {
    return Wrap(
      spacing: AppSpacing.space2,
      runSpacing: AppSpacing.space2,
      children: <Widget>[
        for (final String choice in openStep.choices)
          AppButton.secondary(
            label: capitalizeFirstLetter(choice),
            onPressed: _isSending
                ? null
                : () => unawaited(_sendAnswer(choice)),
          ),
      ],
    );
  }

  Widget _buildWrittenAnswer() {
    final VoidCallback? sendWrittenAnswer = _isSending
        ? null
        : _sendWrittenAnswer;

    return Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: <Widget>[
        Expanded(
          child: MessageField(
            controller: _answerController,
            hintText: writtenAnswerHint,
            fieldLabel: writtenAnswerLabel,
            onSend: sendWrittenAnswer,
            border: _problem == null ? null : _buildProblemBorder(),
          ),
        ),
        const SizedBox(width: AppSpacing.space2),
        AppButton.primary(
          label: sendAnswerLabel,
          icon: AppIconKind.send,
          onPressed: sendWrittenAnswer,
        ),
      ],
    );
  }

  InputBorder _buildProblemBorder() {
    return chooseFieldBorder(context.colors, const <WidgetState>{
      WidgetState.error,
    });
  }

  void _sendWrittenAnswer() {
    final String answer = trimUnicodeWhiteSpace(_answerController.text);
    if (answer.isEmpty) {
      setState(() => _problem = emptyAnswerProblem);
      return;
    }
    unawaited(_sendAnswer(answer));
  }

  Future<void> _sendAnswer(String answer) async {
    if (_isSending) {
      return;
    }

    setState(() {
      _isSending = true;
      _problem = null;
    });

    try {
      await widget.personStepRepository.answerPersonStep(
        runId: widget.openStep.runId,
        stepName: widget.openStep.stepName,
        answer: answer,
      );
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      if (mounted) {
        setState(() {
          _problem = capitalizeFirstLetter(explanation);
          _isSending = false;
        });
      }
      return;
    }

    if (mounted) {
      setState(() => _isSending = false);
    }
  }
}
