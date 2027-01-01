import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:file_selector/file_selector.dart';
import 'package:flutter/foundation.dart';

const String addFileLabel = 'Add a file';

typedef FileAttaching = Future<AttachedFile> Function(String path);

final class MessageFiles extends ChangeNotifier {
  MessageFiles({required FileAttaching attachFile}) : _attachFile = attachFile;

  final FileAttaching _attachFile;
  List<AttachedFile> _files = const <AttachedFile>[];
  String? _problem;
  bool _isAdding = false;
  bool _isDisposed = false;

  List<AttachedFile> get files => _files;

  String? get problem => _problem;

  bool get isAdding => _isAdding;

  bool get hasNothingToShow => _files.isEmpty && _problem == null;

  Future<void> chooseFiles() async {
    final List<XFile> chosen = await openFiles();
    if (chosen.isEmpty || _isDisposed) {
      return;
    }

    _isAdding = true;
    _problem = null;
    notifyListeners();
    try {
      for (final XFile file in chosen) {
        await _add(file.path);
      }
    } finally {
      _isAdding = false;
      if (!_isDisposed) {
        notifyListeners();
      }
    }
  }

  void remove(AttachedFile removed) => forget(<AttachedFile>[removed]);

  void forget(List<AttachedFile> sentFiles) {
    if (_isDisposed) {
      return;
    }
    _files = List<AttachedFile>.unmodifiable(
      _files.where((AttachedFile file) => !sentFiles.contains(file)),
    );
    _problem = null;
    notifyListeners();
  }

  @override
  void dispose() {
    _isDisposed = true;
    super.dispose();
  }

  Future<void> _add(String path) async {
    final SubmitRefusal? refusal = await catchRefusal(
      actionLabel: addFileLabel,
      action: () async {
        final AttachedFile added = await _attachFile(path);
        _files = List<AttachedFile>.unmodifiable(<AttachedFile>[
          ..._files,
          added,
        ]);
      },
    );
    _problem = refusal?.explanation ?? _problem;
  }
}
