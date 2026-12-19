package ai.nomi.driver

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class DriverSerializationTest {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        explicitNulls = false
    }

    @Test
    fun commandsUseTypeDiscriminatorAndRoundTrip() {
        val send = CoreCommand.SendMessage(
            sessionId = "s-1",
            text = "Hello",
            attachmentIds = listOf("a1"),
            clientIdempotencyKey = "idem-1",
        )
        val encoded = json.encodeToString(CoreCommand.serializer(), send)
        val tree = json.parseToJsonElement(encoded).jsonObject
        assertEquals("send_message", tree["type"]?.jsonPrimitive?.content)
        assertEquals(send, json.decodeFromString(CoreCommand.serializer(), encoded))
    }

    @Test
    fun snapshotsAndAttachmentsRoundTripWithValueField() {
        val raw = """
            {
              "type": "attachments",
              "value": [
                {
                  "local_id": "l1",
                  "scope": "home",
                  "filename": "report.pdf",
                  "mime_type": "application/pdf",
                  "byte_len": 42,
                  "size_label": "42 B",
                  "state": "ready",
                  "server_id": "srv-1"
                }
              ]
            }
        """.trimIndent()
        val decoded = json.decodeFromString(SnapshotData.serializer(), raw)
        assertTrue(decoded is SnapshotData.Attachments)
        assertEquals(1, decoded.value.size)
        assertEquals("srv-1", decoded.value[0].serverId)
    }

    @Test
    fun eventStreamItemAndGapRoundTrip() {
        val eventJson = """
            {
              "type": "event",
              "envelope": {
                "event_id": "ev-1",
                "seq": 3,
                "timestamp_ms": 1234,
                "event_type": "chat_updated",
                "payload": {
                  "type": "chat_updated",
                  "session_id": "s-9"
                }
              }
            }
        """.trimIndent()
        val decoded = json.decodeFromString(EventStreamItem.serializer(), eventJson)
        assertTrue(decoded is EventStreamItem.Event)
        assertEquals(3L, decoded.envelope.seq)
        assertEquals(DomainEvent.ChatUpdated("s-9"), decoded.envelope.payload)

        val gapJson = """
            {
              "type": "gap_detected",
              "expected_after_seq": 2,
              "earliest_available_seq": 5,
              "latest_seq": 10
            }
        """.trimIndent()
        val gap = json.decodeFromString(EventStreamItem.serializer(), gapJson)
        assertEquals(EventStreamItem.GapDetected(2, 5, 10), gap)
    }

    @Test
    fun coreErrorMapsCleanlyWithoutRawHttpCodes() {
        val err = CoreError.NetworkError(
            kind = NetworkErrorKind.Offline,
            userMessage = "You appear to be offline.",
        )
        val encoded = json.encodeToString(CoreError.serializer(), err)
        assertEquals(err, json.decodeFromString(CoreError.serializer(), encoded))
        val appErr = err.toAppError()
        assertTrue(!appErr.message.contains("HTTP", ignoreCase = true))
    }
}
