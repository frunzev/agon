import 'dart:async';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/desktop/voice.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';

const String speakLabel = 'Speak';
const String stopSpeakingLabel = 'Stop speaking';
const Duration silenceBeforeSending = Duration(seconds: 2);

class MicrophoneButton extends StatefulWidget {
  const MicrophoneButton({
    required this.voice,
    required this.message,
    required this.isSending,
    required this.onSaid,
    super.key,
  });

  final Voice voice;
  final TextEditingController message;
  final bool isSending;
  final VoidCallback onSaid;

  @override
  State<MicrophoneButton> createState() => _MicrophoneButtonState();
}

class _MicrophoneButtonState extends State<MicrophoneButton> {
  bool _isListening = false;
  String _typedBefore = '';
  String _writtenText = '';
  Timer? _silence;

  @override
  void initState() {
    super.initState();
    widget.message.addListener(_stopWhenThePersonWrites);
  }

  @override
  void didUpdateWidget(MicrophoneButton oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.isSending) {
      _stop();
    }
  }

  @override
  void dispose() {
    widget.message.removeListener(_stopWhenThePersonWrites);
    _silence?.cancel();
    if (_isListening) {
      unawaited(widget.voice.stopListening());
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (_isListening) {
      return AppIconButton.roundPressed(
        label: stopSpeakingLabel,
        icon: AppIconKind.microphone,
        onPressed: _finish,
      );
    }
    return AppIconButton.roundQuiet(
      label: speakLabel,
      icon: AppIconKind.microphone,
      onPressed: () => unawaited(_listen()),
    );
  }

  Future<void> _listen() async {
    _typedBefore = widget.message.text.trimRight();
    _writtenText = widget.message.text;
    setState(() => _isListening = true);
    await _runShowingProblem(
      () => widget.voice.startListening(onHeard: _write, onFailed: _fail),
    );
    if (!mounted || !_isListening) {
      await widget.voice.stopListening();
    }
  }

  Future<void> _runShowingProblem(PersonAction action) async {
    final ActionOutcome outcome = await runShowingRefusal(
      context: context,
      title: speakLabel,
      actionLabel: speakLabel,
      action: action,
    );
    if (outcome == ActionOutcome.refused && mounted) {
      _stop();
    }
  }

  void _stopWhenThePersonWrites() {
    if (widget.message.text != _writtenText) {
      _stop();
    }
  }

  void _write(String heardText) {
    if (!_isListening) {
      return;
    }
    final String message = '$_typedBefore $heardText'.trimLeft();
    _writtenText = message;
    widget.message.value = TextEditingValue(
      text: message,
      selection: TextSelection.collapsed(offset: message.length),
    );
    _silence?.cancel();
    _silence = Timer(silenceBeforeSending, _finish);
  }

  void _fail(String problem) {
    _stop();
    unawaited(
      _runShowingProblem(() async => throw PeopleFacingRefusal(problem)),
    );
  }

  void _finish() {
    _stop();
    widget.onSaid();
  }

  void _stop() {
    _silence?.cancel();
    if (_isListening) {
      setState(() => _isListening = false);
      unawaited(widget.voice.stopListening());
    }
  }
}
