package ai.nomi.driver

import ai.nomi.sdk.PlatformSecretStore
import android.content.Context
import android.util.Base64
import com.google.crypto.tink.Aead
import com.google.crypto.tink.KeyTemplates
import com.google.crypto.tink.RegistryConfiguration
import com.google.crypto.tink.aead.AeadConfig
import com.google.crypto.tink.integration.android.AndroidKeysetManager
import java.io.File

private const val SECRETS_PREFS = "nomi_tokens_prefs"
private const val KEYSET_NAME = "nomi_tokens_keyset"
private const val KEYSET_PREFS = "nomi_tokens_keyset_prefs"
private const val MASTER_KEY_URI = "android-keystore://nomi_tokens_master"
private const val AEAD_TEMPLATE = "AES256_GCM"
private const val ASSOCIATED_DATA_PREFIX = "ai.nomi.driver.secret:"

/**
 * Synchronous Tink AES-256-GCM secret store backed by private SharedPreferences so Rust's
 * blocking CredentialStore callbacks never deadlock on coroutine dispatchers or DataStore.
 */
internal class AndroidPlatformSecretStore(context: Context) : PlatformSecretStore {
    private val appContext = context.applicationContext
    private val prefs by lazy { appContext.getSharedPreferences(SECRETS_PREFS, Context.MODE_PRIVATE) }
    private val aead: Aead by lazy {
        AeadConfig.register()
        AndroidKeysetManager.Builder()
            .withSharedPref(appContext, KEYSET_NAME, KEYSET_PREFS)
            .withKeyTemplate(KeyTemplates.get(AEAD_TEMPLATE))
            .withMasterKeyUri(MASTER_KEY_URI)
            .build()
            .keysetHandle
            .getPrimitive(RegistryConfiguration.get(), Aead::class.java)
    }

    @Synchronized
    override fun readSecret(key: String): String? {
        val encoded = prefs.getString(key, null) ?: return null
        return runCatching {
            val ad = (ASSOCIATED_DATA_PREFIX + key).encodeToByteArray()
            aead.decrypt(Base64.decode(encoded, Base64.NO_WRAP), ad).decodeToString()
        }.getOrNull()
    }

    @Synchronized
    override fun writeSecret(key: String, value: String) {
        val ad = (ASSOCIATED_DATA_PREFIX + key).encodeToByteArray()
        val encrypted = aead.encrypt(value.encodeToByteArray(), ad)
        val encoded = Base64.encodeToString(encrypted, Base64.NO_WRAP)
        prefs.edit().putString(key, encoded).apply()
    }

    @Synchronized
    override fun deleteSecret(key: String) {
        prefs.edit().remove(key).apply()
    }
}

fun createAndroidChatCoreDriver(
    context: Context,
    baseUrl: String,
    dataDir: String = File(context.applicationContext.filesDir, "nomi-sdk").absolutePath,
    logLevel: String = "info",
    eventBufferCapacity: Int = 256,
): ChatCoreDriver = createUniffiChatCoreDriver(
    config = DriverConfig(
        baseUrl = baseUrl,
        dataDir = dataDir,
        logLevel = logLevel,
        eventBufferCapacity = eventBufferCapacity,
    ),
    secretStore = AndroidPlatformSecretStore(context),
)
