package ai.nomi.feature.files

import androidx.compose.runtime.Composable


/**
 * The system's own file picker (Android's document picker, iOS's Files sheet, the desktop's file dialog), any type, several
 * at once. The returned action opens it; [onPicked] gets what the person chose, and isn't called when they cancel. Null
 * where this screen can't open one.
 */
@Composable
expect fun rememberFilePicker(onPicked: (List<PickedFile>) -> Unit): (() -> Unit)?
