import java.nio.channels.FileChannel
import java.nio.channels.FileLock
import java.nio.channels.OverlappingFileLockException
import java.nio.file.Files
import java.nio.file.StandardOpenOption
import org.gradle.api.Action
import org.gradle.api.Task
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.provider.Provider
import org.gradle.api.services.BuildService
import org.gradle.api.services.BuildServiceParameters

abstract class SdkInteropLockService : BuildService<SdkInteropLockService.Params>, AutoCloseable {
    interface Params : BuildServiceParameters {
        val lockFile: RegularFileProperty
    }

    private val guard = Any()
    private var channel: FileChannel? = null
    private var fileLock: FileLock? = null

    fun acquire() {
        synchronized(guard) {
            if (fileLock != null) return
            val path = parameters.lockFile.get().asFile.toPath()
            path.parent?.let { Files.createDirectories(it) }
            val ch = FileChannel.open(path, StandardOpenOption.CREATE, StandardOpenOption.WRITE)
            var acquired: FileLock? = null
            try {
                while (acquired == null) {
                    acquired = try {
                        ch.lock()
                    } catch (_: OverlappingFileLockException) {
                        Thread.sleep(50)
                        null
                    }
                }
                channel = ch
                fileLock = acquired
            } catch (e: Throwable) {
                if (acquired != null && acquired.isValid) {
                    runCatching { acquired.release() }
                }
                runCatching { ch.close() }
                throw e
            }
        }
    }

    override fun close() {
        synchronized(guard) {
            val lock = fileLock
            val ch = channel
            fileLock = null
            channel = null
            if (lock != null && lock.isValid) {
                runCatching { lock.release() }
            }
            if (ch != null) {
                runCatching { ch.close() }
            }
        }
    }
}

class AcquireSdkInteropLockAction(
    private val service: Provider<SdkInteropLockService>,
) : Action<Task> {
    override fun execute(task: Task) {
        service.get().acquire()
    }
}
