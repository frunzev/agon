import 'dart:async';

import 'package:agent_orchestration/features/tasks/answer_question/attention_card.dart';
import 'package:agent_orchestration/features/tasks/answer_question/person_step_heading.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/field_theme.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/field_problem.dart';
import 'package:agent_orchestration/shared/widgets/forms/message_field.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/material.dart';

const String whatCameInLabel = 'What came in';
const String writtenAnswerHint = 'Or write an answer';
const String onlyAnswerHint = 'Write an answer';
const String writtenAnswerLabel = 'Your answer';
const String sendAnswerLabel = 'Send';
const String emptyAnswerProblem = 'Write an answer first';
const double _resultMaximumHeight = 160;

String describeQuestionTitle(String stepName) => '$stepName asks you';

class PersonStepCard extends StatefulWidget {
  const PersonStepCard({
    required this.openStep,
    required this.incomingResults,
    required this.contextLine,
    required this.personStepRepository,
    this.runLink,
    super.key,
  });

  final OpenPersonStep openStep;
  final List<RunStep> incomingResults;
  final String? contextLine;
  final PersonStepRepository personStepRepository;
  final RunLink? runLink;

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

    final Widget card = ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: AppSizes.measure),
      child: AttentionCard(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: spaceVertically(<Widget>[
            PersonStepHeading(
              title: describeQuestionTitle(openStep.stepName),
              contextLine: widget.contextLine,
              runLink: widget.runLink,
            ),
            Text(openStep.question, style: context.textStyles.body),
            ..._buildIncomingResults(),
            if (openStep.choices.isNotEmpty) _buildChoiceButtons(openStep),
            Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              spacing: AppSpacing.space2,
              children: <Widget>[
                _buildWrittenAnswer(),
                if (problem != null) FieldProblem(problem),
              ],
            ),
          ], AppSpacing.space4),
        ),
      ),
    );

    return Align(alignment: Alignment.centerLeft, child: card);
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
            ConstrainedBox(
              constraints: const BoxConstraints(
                maxHeight: _resultMaximumHeight,
              ),
              child: SingleChildScrollView(
                child: DefaultTextStyle.merge(
                  style: context.textStyles.bodyMuted,
                  child: MarkdownView(text: step.result ?? ''),
                ),
              ),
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

    return IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AppSpacing.space2,
        children: <Widget>[
          Expanded(
            child: MessageField(
              controller: _answerController,
              hintText: widget.openStep.choices.isEmpty
                  ? onlyAnswerHint
                  : writtenAnswerHint,
              fieldLabel: writtenAnswerLabel,
              onSend: sendWrittenAnswer,
              border: _problem == null ? null : _buildProblemBorder(),
            ),
          ),
          AppButton.primary(
            label: sendAnswerLabel,
            icon: AppIconKind.send,
            onPressed: sendWrittenAnswer,
          ),
        ],
      ),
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
          _problem = explanation;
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
