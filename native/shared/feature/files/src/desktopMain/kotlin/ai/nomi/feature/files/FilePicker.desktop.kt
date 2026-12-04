package ai.nomi.feature.files

import ai.nomi.feature.files.resources.Res
import ai.nomi.feature.files.resources.attach_file
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import org.jetbrains.compose.resources.stringResource
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.awt.FileDialog
import java.awt.Frame
import java.io.File
import java.nio.file.Files

@Composable
actual fun rememberFilePicker(onPicked: (List<PickedFile>) -> Unit): (() -> Unit)? {
    val latest = rememberUpdatedState(onPicked)
    // `attach_file`: what the system's file picker is titled.
    val title by rememberUpdatedState(stringResource(Res.string.attach_file))
    return remember {
        {
            // The system's own dialog (modal, so this returns once the person has chosen or cancelled).
            val dialog = FileDialog(null as Frame?, title, FileDialog.LOAD).apply { isMultipleMode = true }
            dialog.isVisible = true
            val files = dialog.files.orEmpty().filter(File::isFile)
            dialog.dispose()
            if (files.isNotEmpty()) latest.value(files.map(::picked))
        }
    }
}

private fun picked(file: File): PickedFile {
    val mime = runCatching { Files.probeContentType(file.toPath()) }.getOrNull().orEmpty()
    return PickedFile(file.name, mime, file.length()) { withContext(Dispatchers.IO) { file.readBytes() } }
}
