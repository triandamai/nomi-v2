@file:OptIn(ExperimentalForeignApi::class, BetaInteropApi::class)

package ai.nomi.driver

import ai.nomi.sdk.PlatformSecretStore
import kotlinx.cinterop.BetaInteropApi
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.alloc
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.ptr
import kotlinx.cinterop.value
import platform.CoreFoundation.CFDictionaryAddValue
import platform.CoreFoundation.CFDictionaryCreateMutable
import platform.CoreFoundation.CFMutableDictionaryRef
import platform.CoreFoundation.CFRelease
import platform.CoreFoundation.CFTypeRefVar
import platform.CoreFoundation.kCFBooleanTrue
import platform.CoreFoundation.kCFTypeDictionaryKeyCallBacks
import platform.CoreFoundation.kCFTypeDictionaryValueCallBacks
import platform.Foundation.CFBridgingRelease
import platform.Foundation.CFBridgingRetain
import platform.Foundation.NSApplicationSupportDirectory
import platform.Foundation.NSData
import platform.Foundation.NSFileManager
import platform.Foundation.NSNumber
import platform.Foundation.NSString
import platform.Foundation.NSURL
import platform.Foundation.NSURLIsExcludedFromBackupKey
import platform.Foundation.NSUTF8StringEncoding
import platform.Foundation.NSUserDomainMask
import platform.Foundation.create
import platform.Foundation.dataUsingEncoding
import platform.Security.SecItemAdd
import platform.Security.SecItemCopyMatching
import platform.Security.SecItemDelete
import platform.Security.SecItemUpdate
import platform.Security.errSecItemNotFound
import platform.Security.errSecSuccess
import platform.Security.kSecAttrAccessible
import platform.Security.kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
import platform.Security.kSecAttrAccount
import platform.Security.kSecAttrService
import platform.Security.kSecClass
import platform.Security.kSecClassGenericPassword
import platform.Security.kSecMatchLimit
import platform.Security.kSecMatchLimitOne
import platform.Security.kSecReturnData
import platform.Security.kSecValueData

private const val KEYCHAIN_SERVICE = "ai.nomi.app.tokens"

internal class IosPlatformSecretStore : PlatformSecretStore {
    override fun readSecret(key: String): String? = memScoped {
        val result = alloc<CFTypeRefVar>()
        val status = withQuery(account = key, returnData = true) { SecItemCopyMatching(it, result.ptr) }
        if (status != errSecSuccess) return@memScoped null
        val data = CFBridgingRelease(result.value) as? NSData ?: return@memScoped null
        NSString.create(data = data, encoding = NSUTF8StringEncoding)?.toString()
    }

    override fun writeSecret(key: String, value: String) {
        val data = NSString.create(string = value).dataUsingEncoding(NSUTF8StringEncoding) ?: return
        val retainedData = CFBridgingRetain(data)
        try {
            val updated = withQuery(account = key, returnData = false) { query ->
                val changes = CFDictionaryCreateMutable(
                    null,
                    0,
                    kCFTypeDictionaryKeyCallBacks.ptr,
                    kCFTypeDictionaryValueCallBacks.ptr,
                )!!
                try {
                    CFDictionaryAddValue(changes, kSecValueData, retainedData)
                    SecItemUpdate(query, changes)
                } finally {
                    CFRelease(changes)
                }
            }
            if (updated == errSecItemNotFound) {
                withQuery(account = key, returnData = false) { query ->
                    CFDictionaryAddValue(query, kSecValueData, retainedData)
                    CFDictionaryAddValue(
                        query,
                        kSecAttrAccessible,
                        kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
                    )
                    SecItemAdd(query, null)
                }
            }
        } finally {
            CFRelease(retainedData)
        }
    }

    override fun deleteSecret(key: String) {
        withQuery(account = key, returnData = false) { SecItemDelete(it) }
    }

    private inline fun <T> withQuery(
        account: String,
        returnData: Boolean,
        block: (CFMutableDictionaryRef) -> T,
    ): T {
        val dict = CFDictionaryCreateMutable(
            null,
            0,
            kCFTypeDictionaryKeyCallBacks.ptr,
            kCFTypeDictionaryValueCallBacks.ptr,
        )!!
        val serviceRef = CFBridgingRetain(KEYCHAIN_SERVICE)
        val accountRef = CFBridgingRetain(account)
        try {
            CFDictionaryAddValue(dict, kSecClass, kSecClassGenericPassword)
            CFDictionaryAddValue(dict, kSecAttrService, serviceRef)
            CFDictionaryAddValue(dict, kSecAttrAccount, accountRef)
            if (returnData) {
                CFDictionaryAddValue(dict, kSecReturnData, kCFBooleanTrue)
                CFDictionaryAddValue(dict, kSecMatchLimit, kSecMatchLimitOne)
            }
            return block(dict)
        } finally {
            CFRelease(serviceRef)
            CFRelease(accountRef)
            CFRelease(dict)
        }
    }
}

private fun defaultIosDataDir(): String {
    val fm = NSFileManager.defaultManager
    val base = fm.URLForDirectory(
        directory = NSApplicationSupportDirectory,
        inDomain = NSUserDomainMask,
        appropriateForURL = null,
        create = true,
        error = null,
    )
    val dirUrl = base?.URLByAppendingPathComponent("nomi-sdk", isDirectory = true)
    if (dirUrl != null) {
        fm.createDirectoryAtURL(dirUrl, withIntermediateDirectories = true, attributes = null, error = null)
        (dirUrl as NSURL).setResourceValue(
            NSNumber(bool = true),
            forKey = NSURLIsExcludedFromBackupKey,
            error = null,
        )
        dirUrl.path?.let { return it }
    }
    error("Could not resolve Application Support directory for Nomi engine")
}

fun createIosChatCoreDriver(
    baseUrl: String,
    dataDir: String = defaultIosDataDir(),
    logLevel: String = "info",
    eventBufferCapacity: Int = 256,
): ChatCoreDriver = createUniffiChatCoreDriver(
    config = DriverConfig(
        baseUrl = baseUrl,
        dataDir = dataDir,
        logLevel = logLevel,
        eventBufferCapacity = eventBufferCapacity,
    ),
    secretStore = IosPlatformSecretStore(),
)
