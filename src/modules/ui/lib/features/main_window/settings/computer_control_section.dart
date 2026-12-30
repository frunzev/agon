import 'dart:async';

import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

const String controlComputerLabel = 'Agon controls this computer';
const String _controlComputerHint =
    'Sees the screen, clicks and types in every app.';

class ComputerControlSection extends StatefulWidget {
  const ComputerControlSection({required this.control, super.key});

  final DesktopControl control;

  @override
  State<ComputerControlSection> createState() =>
      _ComputerControlSectionState();
}

class _ComputerControlSectionState extends State<ComputerControlSection> {
  ChangeProgress _progress = ChangeProgress.idle;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.control,
      builder: _buildSection,
    );
  }

  Widget _buildSection(BuildContext context, Widget? _) {
    final String hint = _progress.problem ?? _controlComputerHint;
    final ListRowData controlRow = ListRowData(
      main: ListRowMain(
        title: controlComputerLabel,
        subtitle: <TextSegment>[TextSegment(hint)],
      ),
      end: SwitchToggle(
        semanticLabel: controlComputerLabel,
        value: widget.control.isAllowed,
        onChanged: _progress.isChanging ? null : _change,
      ),
    );

    return PageSection(
      title: productName,
      children: <Widget>[
        ResponsiveList.plain(rows: <ListRowData>[controlRow]),
      ],
    );
  }

  void _change(bool isAllowed) {
    final PersonAction change = isAllowed
        ? widget.control.allow
        : widget.control.forbid;
    unawaited(
      trackChangeProgress(change: change, showProgress: _showProgress),
    );
  }

  void _showProgress(ChangeProgress progress) {
    if (mounted) {
      setState(() => _progress = progress);
    }
  }
}
