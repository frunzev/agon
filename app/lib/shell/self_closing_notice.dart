import 'dart:async';

import 'package:flutter/widgets.dart';

const Duration noticeTime = Duration(seconds: 8);

class SelfClosingNotice extends StatefulWidget {
  const SelfClosingNotice({
    required this.onClosed,
    required this.child,
    super.key,
  });

  final VoidCallback onClosed;
  final Widget child;

  @override
  State<SelfClosingNotice> createState() => _SelfClosingNoticeState();
}

class _SelfClosingNoticeState extends State<SelfClosingNotice> {
  Timer? _closing;

  @override
  void initState() {
    super.initState();
    _startClosing();
  }

  @override
  void dispose() {
    _stopClosing();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return MouseRegion(
      onEnter: (_) => _stopClosing(),
      onExit: (_) => _startClosing(),
      child: widget.child,
    );
  }

  void _startClosing() {
    _closing = Timer(noticeTime, () => widget.onClosed());
  }

  void _stopClosing() {
    _closing?.cancel();
  }
}
