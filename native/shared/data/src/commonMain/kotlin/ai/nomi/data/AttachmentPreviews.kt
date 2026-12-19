package ai.nomi.data

import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlin.io.encoding.Base64
import kotlin.io.encoding.ExperimentalEncodingApi

private const val PREVIEWS_KEPT = 48

class AttachmentPreviews(
    private val driver: ChatCoreDriver,
    private val log: (String) -> Unit = {},
) {
    private val lock = Mutex()
    private val kept = LinkedHashMap<String, ByteArray>()

    @OptIn(ExperimentalEncodingApi::class)
    suspend fun preview(id: String): ByteArray? {
        lock.withLock { kept[id] }?.let { return it }
        val bytes = try {
            val outcome = driver.execute(CoreCommand.FetchAttachmentBytes(attachmentId = id, preview = true))
            val payload = (outcome.result as? CommandResultData.Payload)?.value ?: return null
            val b64 = (payload.jsonObject["bytes_base64"] as? JsonPrimitive)?.contentOrNull ?: return null
            Base64.decode(b64)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            log("attachments: no preview for $id: ${error.message}")
            return null
        }
        lock.withLock {
            kept[id] = bytes
            while (kept.size > PREVIEWS_KEPT) kept.remove(kept.keys.first())
        }
        return bytes
    }
}
