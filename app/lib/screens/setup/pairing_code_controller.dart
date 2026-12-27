import 'package:flutter/widgets.dart';

final RegExp _smallLetter = RegExp('[a-z]');

class PairingCodeController extends TextEditingController {
  @override
  TextSpan buildTextSpan({
    required BuildContext context,
    required bool withComposing,
    TextStyle? style,
  }) {
    final String codeInCapitals = text.replaceAllMapped(
      _smallLetter,
      _writeInCapitals,
    );

    return TextSpan(text: codeInCapitals, style: style);
  }
}

String _writeInCapitals(Match smallLetter) {
  return smallLetter.group(0)!.toUpperCase();
}
