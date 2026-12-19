package ai.nomi.driver

import ai.nomi.sdk.CommandEnvelopeFfi
import ai.nomi.sdk.CoreEngineHandle
import ai.nomi.sdk.CoreErrorFfi
import ai.nomi.sdk.EngineConfigFfi
import ai.nomi.sdk.LiveFilterFfi
import ai.nomi.sdk.PlatformSecretStore
import ai.nomi.sdk.SnapshotQueryFfi
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.isActive
import kotlinx.serialization.json.Json
import kotlin.time.Clock

internal val DriverJson: Json = Json {
    ignoreUnknownKeys = true
    encodeDefaults = true
    explicitNulls = false
}

internal fun createUniffiChatCoreDriver(
    config: DriverConfig,
    secretStore: PlatformSecretStore,
): ChatCoreDriver {
    val ffiConfig = EngineConfigFfi(
        baseUrl = config.baseUrl,
        dataDir = config.dataDir,
        logLevel = config.logLevel,
        eventBufferCapacity = config.eventBufferCapacity.toUInt(),
    )
    return UniffiChatCoreDriver(CoreEngineHandle(ffiConfig, secretStore))
}

internal class UniffiChatCoreDriver(
    private val handle: CoreEngineHandle,
) : ChatCoreDriver {
    override suspend fun start() {
        try {
            handle.start()
        } catch (e: CancellationException) {
            throw e
        } catch (e: CoreErrorFfi.Engine) {
            throw decodeCoreError(e)
        }
    }

    override suspend fun shutdown() {
        handle.shutdown()
    }

    override suspend fun execute(
        command: CoreCommand,
        expectedAccountId: String?,
        commandId: String,
    ): CommandOutcome {
        val commandJson = DriverJson.encodeToString(CoreCommand.serializer(), command)
        val envelope = CommandEnvelopeFfi(
            commandId = commandId,
            issuedAtMs = Clock.System.now().toEpochMilliseconds().coerceAtLeast(0L).toULong(),
            expectedAccountId = expectedAccountId,
            commandJson = commandJson,
        )
        val outcome = try {
            handle.execute(envelope)
        } catch (e: CancellationException) {
            throw e
        } catch (e: CoreErrorFfi.Engine) {
            throw decodeCoreError(e)
        }
        val result = DriverJson.decodeFromString(CommandResultData.serializer(), outcome.resultJson)
        return CommandOutcome(
            commandId = outcome.commandId,
            committedSeq = outcome.committedSeq.toLong(),
            result = result,
        )
    }

    override suspend fun getSnapshot(query: SnapshotQuery): SnapshotResponse {
        val queryJson = DriverJson.encodeToString(SnapshotQuery.serializer(), query)
        val response = try {
            handle.getSnapshot(SnapshotQueryFfi(queryJson))
        } catch (e: CancellationException) {
            throw e
        } catch (e: CoreErrorFfi.Engine) {
            throw decodeCoreError(e)
        }
        val data = DriverJson.decodeFromString(SnapshotData.serializer(), response.dataJson)
        return SnapshotResponse(
            asOfSeq = response.asOfSeq.toLong(),
            capturedAtMs = response.capturedAtMs.toLong(),
            data = data,
        )
    }

    override fun observeEvents(afterSeq: Long?, bufferCapacity: Int): Flow<EventStreamItem> = flow {
        val sub = handle.subscribeEvents(
            afterSeq = afterSeq?.coerceAtLeast(0L)?.toULong(),
            bufferCapacity = bufferCapacity.coerceAtLeast(16).toUInt(),
        )
        try {
            while (currentCoroutineContext().isActive) {
                val batch = sub.nextBatch(maxItems = 64u, waitTimeoutMs = 250uL)
                for (item in batch.items) {
                    emit(DriverJson.decodeFromString(EventStreamItem.serializer(), item.payloadJson))
                }
                if (batch.closed) break
            }
        } finally {
            sub.cancel()
            sub.close()
        }
    }

    override fun observeLive(filter: LiveFilter, bufferCapacity: Int): Flow<LiveNotification> = flow {
        val sub = handle.subscribeLive(
            filter = LiveFilterFfi(
                sessionId = filter.sessionId,
                includeLogs = filter.includeLogs,
                includeTransport = filter.includeTransport,
            ),
            bufferCapacity = bufferCapacity.coerceAtLeast(16).toUInt(),
        )
        try {
            while (currentCoroutineContext().isActive) {
                val batch = sub.nextBatch(maxItems = 64u, waitTimeoutMs = 250uL)
                for (item in batch.items) {
                    emit(DriverJson.decodeFromString(LiveNotification.serializer(), item.payloadJson))
                }
                if (batch.closed) break
            }
        } finally {
            sub.cancel()
            sub.close()
        }
    }

    override fun deviceId(): String = handle.deviceId()

    override fun setAppForeground(foreground: Boolean) {
        handle.setAppForeground(foreground)
    }

    override fun engineVersion(): String = handle.engineVersion()

    private fun decodeCoreError(ffi: CoreErrorFfi.Engine): CoreDriverException {
        val decoded = runCatching {
            DriverJson.decodeFromString(CoreError.serializer(), ffi.payloadJson)
        }.getOrElse {
            CoreError.InternalError(userMessage = ffi.userMessage)
        }
        return CoreDriverException(decoded, retryable = ffi.retryable)
    }
}
