import 'dart:async';

import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';

typedef ReadSavedSwitch = Future<bool> Function();
typedef SaveSwitch = Future<void> Function({required bool isOn});

class SavedSwitch extends StatefulWidget {
  const SavedSwitch({
    required this.label,
    required this.hint,
    required this.readSaved,
    required this.save,
    this.rowsBefore = const <ListRowData>[],
    this.rowsAfter = const <ListRowData>[],
    super.key,
  });

  final String label;
  final String hint;
  final ReadSavedSwitch readSaved;
  final SaveSwitch save;
  final List<ListRowData> rowsBefore;
  final List<ListRowData> rowsAfter;

  @override
  State<SavedSwitch> createState() => _SavedSwitchState();
}

class _SavedSwitchState extends State<SavedSwitch> {
  bool? _isOn;
  ChangeProgress _progress = ChangeProgress.idle;

  @override
  void initState() {
    super.initState();
    unawaited(_track(_readSaved));
  }

  @override
  Widget build(BuildContext context) {
    final bool? isOn = _isOn;
    final String hint = _progress.problem ?? widget.hint;

    return ResponsiveList.plain(
      rows: <ListRowData>[
        ...widget.rowsBefore,
        ListRowData(
          main: ListRowMain(
            title: widget.label,
            subtitle: <TextSegment>[TextSegment(hint)],
          ),
          end: isOn == null ? null : _buildToggle(isOn),
        ),
        ...widget.rowsAfter,
      ],
    );
  }

  Widget _buildToggle(bool isOn) {
    return SwitchToggle(
      semanticLabel: widget.label,
      value: isOn,
      onChanged: _progress.isChanging
          ? null
          : (bool isOn) => unawaited(_track(() => _save(isOn: isOn))),
    );
  }

  Future<void> _save({required bool isOn}) async {
    await widget.save(isOn: isOn);
    await _readSaved();
  }

  Future<void> _readSaved() async {
    final bool isOn = await widget.readSaved();
    if (mounted) {
      setState(() => _isOn = isOn);
    }
  }

  Future<void> _track(PersonAction change) {
    return trackChangeProgress(change: change, showProgress: _showProgress);
  }

  void _showProgress(ChangeProgress progress) {
    if (mounted) {
      setState(() => _progress = progress);
    }
  }
}
