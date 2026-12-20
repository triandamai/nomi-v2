package ai.nomi.data

import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ChatSnapshot
import ai.nomi.driver.ChatsSnapshot
import ai.nomi.driver.HomeSnapshot
import ai.nomi.driver.MessageDeliveryStatus
import ai.nomi.driver.ModelsSnapshot
import ai.nomi.driver.ProjectToolsSnapshot
import ai.nomi.driver.ProjectWorkspaceSnapshot
import ai.nomi.driver.ProjectedMessage
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class SnapshotMappersTest {
    @Test
    fun mapsChatsAndChatSnapshots() {
        val chats = ChatsSnapshot(
            sessions = listOf(
                buildJsonObject {
                    put("id", "s1")
                    put("title", "Planning")
                    put("last_message_preview", "Let's go")
                    put("updated_at", 42L)
                    put("unread", true)
                },
            ),
            activeAgentActivities = listOf(
                buildJsonObject {
                    put("agent_session_id", "a1")
                    put("session_id", "s1")
                    put("agent_type", "coder")
                    put("phase", "thinking")
                    put("updated_at", 43L)
                },
            ),
        )
        assertEquals("Planning", chats.toSessions().single().title)
        assertTrue(chats.toSessions().single().unread)
        assertEquals("coder", chats.toActiveActivities().single().agentType)

        val chat = ChatSnapshot(
            sessionId = "s1",
            messages = listOf(
                ProjectedMessage(
                    id = "m1",
                    sessionId = "s1",
                    role = "user",
                    text = "Hi",
                    deliveryStatus = MessageDeliveryStatus.Sending,
                    createdAtMs = 100L,
                ),
            ),
            streamingDraftText = "Hello",
            streamingDraftPhase = "writing",
            streamingDraftAgent = "t1",
        )
        val state = chat.toChatState()
        assertEquals(MESSAGE_STATUS_SENDING, state.messages.single().status)
        assertEquals("Hello", state.draft?.text)
        assertEquals("writing", state.draft?.phase)
    }

    @Test
    fun keepsTheEnginesThinkingOnTheMessage() {
        val reply = ProjectedMessage(
            id = "a1",
            sessionId = "s1",
            role = "assistant",
            text = "Here's the plan",
            thinking = listOf("Check the weather", "Then the market hours"),
        ).toDomainMessage()
        assertEquals(listOf("Check the weather", "Then the market hours"), reply.thinking)
        assertEquals(false, reply.thinkingOnly)

        val live = ProjectedMessage(
            id = "t1",
            sessionId = "s1",
            role = "assistant",
            text = "",
            thinking = listOf("Working on it"),
            thinkingOnly = true,
        ).toDomainMessage()
        assertTrue(live.thinkingOnly)
    }

    @Test
    fun turnsTheEnginesTypedBlocksBackIntoTheServersKinds() {
        val message = ProjectedMessage(
            id = "a1",
            sessionId = "s1",
            role = "assistant",
            text = "Done",
            blocks = listOf(
                buildJsonObject { put("type", "reasoning"); put("text", "Thinking it over") },
                buildJsonObject {
                    put("type", "approval"); put("id", "ap1"); put("tool_name", "delete_file")
                    put("description", "Delete old.js"); put("status", "pending")
                },
                buildJsonObject {
                    put("type", "file_change"); put("path", "a.ts"); put("action", "updated")
                    put("content", "new"); put("previous_content", "old")
                },
                buildJsonObject {
                    put("type", "file_change"); put("path", "b.ts"); put("action", "deleted")
                    put("content", kotlinx.serialization.json.JsonNull); put("previous_content", "gone")
                },
                buildJsonObject {
                    put("type", "view"); put("view_name", "table")
                    put("payload", buildJsonObject { put("kind", "table"); put("view", "table") })
                },
                buildJsonObject {
                    put("type", "questions")
                    put("payload", buildJsonObject { put("intro", "Pick one"); put("questions", buildJsonArray {}) })
                },
                buildJsonObject { put("type", "notice"); put("text", "Deployed") },
                buildJsonObject { put("type", "notice"); put("text", kotlinx.serialization.json.JsonNull) },
                buildJsonObject { put("type", "run_failed") },
                buildJsonObject { put("type", "unknown"); put("raw_kind", "mystery") },
                buildJsonObject { put("kind", "todo_list"); put("items", buildJsonArray {}) },
            ),
        ).toDomainMessage()
        val blocks = kotlinx.serialization.json.Json.parseToJsonElement(assertNotNull(message.contentJson))
            as kotlinx.serialization.json.JsonArray
        val kinds = blocks.map { (it as kotlinx.serialization.json.JsonObject)["kind"]?.let { k -> (k as kotlinx.serialization.json.JsonPrimitive).content } }
        assertEquals(
            listOf(
                "reasoning", "approval_request", "file_write", "file_delete", "table", "questions",
                "project_event", "summary", "run_failed", "mystery", "todo_list",
            ),
            kinds,
        )
        val write = blocks[2] as kotlinx.serialization.json.JsonObject
        assertEquals("old", (write["previous_content"] as kotlinx.serialization.json.JsonPrimitive).content)
        val questions = blocks[5] as kotlinx.serialization.json.JsonObject
        assertEquals("Pick one", (questions["intro"] as kotlinx.serialization.json.JsonPrimitive).content)
        val notice = blocks[6] as kotlinx.serialization.json.JsonObject
        assertEquals("Deployed", (notice["text"] as kotlinx.serialization.json.JsonPrimitive).content)
    }

    @Test
    fun mapsHomeModelsAndProjectSnapshots() {
        val home = HomeSnapshot(
            summary = buildJsonObject {
                put("timezone", "Asia/Jakarta")
                put("crew", buildJsonArray {
                    add(buildJsonObject {
                        put("agent_type", "nomi")
                        put("name", "Nomi")
                        put("state", "working")
                    })
                })
            },
        )
        assertEquals("Asia/Jakarta", home.toSummaryDto().timezone)
        assertEquals("Nomi", home.toCrewList().single().name)

        val models = ModelsSnapshot(
            overview = buildJsonObject {
                put("options", buildJsonObject {
                    put("groups", buildJsonArray {
                        add(buildJsonObject {
                            put("id", "g1")
                            put("source", "admin")
                            put("label", "Nomi")
                            put("models", buildJsonArray {
                                add(buildJsonObject {
                                    put("key", "m1")
                                    put("label", "Model One")
                                })
                            })
                        })
                    })
                })
                put("providers", buildJsonArray {
                    add(buildJsonObject {
                        put("id", "openai")
                        put("name", "OpenAI")
                    })
                })
            },
        )
        assertEquals("Model One", models.toOptionsDto()?.groups?.single()?.models?.single()?.label)
        assertEquals("OpenAI", models.toProviders().single().name)

        val workspace = ProjectWorkspaceSnapshot(
            projectId = "p1",
            detail = buildJsonObject {
                put("id", "p1")
                put("name", "Site")
                put("session_id", "s1")
                put("backend", "relay")
            },
            files = listOf(buildJsonObject {
                put("path", "index.html")
                put("content_type", "text/html")
                put("size_bytes", 120L)
            }),
            showcase = buildJsonObject {
                put("showcase", true)
                put("can_edit", true)
            },
        )
        val info = assertNotNull(workspace.toInfo())
        assertTrue(info.relay)
        assertEquals("index.html", info.files.single().path)
        assertEquals(true, workspace.toShowcaseInfo()?.showcase)

        val tools = ProjectToolsSnapshot(
            projectId = "p1",
            domains = listOf(buildJsonObject {
                put("hostname", "site.nomi.build")
                put("subdomain", "site")
                put("can_edit", true)
            }),
            tables = listOf(buildJsonObject {
                put("name", "users")
                put("rows_estimate", 10L)
                put("schema", "public")
            }),
        )
        assertEquals("site.nomi.build", tools.toAddress()?.hostname)
        assertEquals("users", tools.toProjectData(relayMode = false).tables.single().name)
    }

    @Test
    fun mapsAccountProfileOnlyWhenPresent() {
        assertNull(AccountSnapshot(userId = "u1").toProfileDto())
        val profile = assertNotNull(
            AccountSnapshot(userId = "u1", email = "ana@nomi.test", displayName = "Ana").toProfileDto(),
        )
        assertEquals("ana@nomi.test", profile.email)
        assertEquals("Ana", profile.displayName)
    }
}
