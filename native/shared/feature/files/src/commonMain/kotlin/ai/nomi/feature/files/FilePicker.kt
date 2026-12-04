package ai.nomi.feature.files

import androidx.compose.runtime.Composable

/** `attach_file`: what the system's file picker is titled, where it has a title. */
internal const val ATTACH_FILE_TITLE = "Upload a file"

/**
 * The system's own file picker (Android's document picker, iOS's Files sheet, the desktop's file dialog), any type, several
 * at once. The returned action opens it; [onPicked] gets what the person chose, and isn't called when they cancel. Null
 * where this screen can't open one.
 */
@Composable
expect fun rememberFilePicker(onPicked: (List<PickedFile>) -> Unit): (() -> Unit)?
