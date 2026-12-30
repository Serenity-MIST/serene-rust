package dev.serene.phone

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.net.Socket
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.MessageDigest
import java.security.Principal
import java.security.PrivateKey
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLEngine
import javax.net.ssl.SSLSocket
import javax.net.ssl.X509ExtendedKeyManager
import javax.net.ssl.X509ExtendedTrustManager

/** This phone's own certificate, whose key never leaves its safe, and connections in which both sides know the other by the certificate. */
object Keys {
    private const val NAME = "serene-phone"

    fun printOf(cert: ByteArray): String = MessageDigest.getInstance("SHA-256").digest(cert).joinToString("") { "%02x".format(it) }

    private val store: KeyStore by lazy {
        KeyStore.getInstance("AndroidKeyStore").apply {
            load(null)
            if (!containsAlias(NAME)) {
                val how = KeyGenParameterSpec.Builder(NAME, KeyProperties.PURPOSE_SIGN or KeyProperties.PURPOSE_VERIFY)
                    .setDigests(KeyProperties.DIGEST_NONE, KeyProperties.DIGEST_SHA256, KeyProperties.DIGEST_SHA384, KeyProperties.DIGEST_SHA512)
                    .setAlgorithmParameterSpec(java.security.spec.ECGenParameterSpec("secp256r1")).build()
                KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, "AndroidKeyStore").apply { initialize(how) }.generateKeyPair()
            }
        }
    }

    private object Own : X509ExtendedKeyManager() {
        override fun getClientAliases(t: String?, i: Array<out Principal>?) = arrayOf(NAME)
        override fun chooseClientAlias(t: Array<out String>?, i: Array<out Principal>?, s: Socket?) = NAME
        override fun chooseEngineClientAlias(t: Array<out String>?, i: Array<out Principal>?, e: SSLEngine?) = NAME
        override fun getServerAliases(t: String?, i: Array<out Principal>?) = arrayOf(NAME)
        override fun chooseServerAlias(t: String?, i: Array<out Principal>?, s: Socket?) = NAME
        override fun chooseEngineServerAlias(t: String?, i: Array<out Principal>?, e: SSLEngine?) = NAME
        override fun getCertificateChain(a: String?) = arrayOf(store.getCertificate(NAME) as X509Certificate)
        override fun getPrivateKey(a: String?) = store.getKey(NAME, null) as PrivateKey
    }

    /** Takes the one certificate it is made for; the handshake proves that the other side has its key. */
    private class Only(val print: String) : X509ExtendedTrustManager() {
        fun check(c: Array<out X509Certificate>?) { if (c.isNullOrEmpty() || printOf(c[0].encoded) != print) throw CertificateException("not the paired computer") }
        override fun checkClientTrusted(c: Array<out X509Certificate>?, a: String?) = check(c)
        override fun checkServerTrusted(c: Array<out X509Certificate>?, a: String?) = check(c)
        override fun checkClientTrusted(c: Array<out X509Certificate>?, a: String?, s: Socket?) = check(c)
        override fun checkServerTrusted(c: Array<out X509Certificate>?, a: String?, s: Socket?) = check(c)
        override fun checkClientTrusted(c: Array<out X509Certificate>?, a: String?, e: SSLEngine?) = check(c)
        override fun checkServerTrusted(c: Array<out X509Certificate>?, a: String?, e: SSLEngine?) = check(c)
        override fun getAcceptedIssuers() = arrayOf<X509Certificate>()
    }

    fun context(print: String): SSLContext = SSLContext.getInstance("TLS").apply { init(arrayOf(Own), arrayOf(Only(print)), null) }

    /** Makes an open connection a safe one: `client` when this phone opened it. */
    fun secure(tcp: Socket, print: String, client: Boolean): SSLSocket {
        val s = context(print).socketFactory.createSocket(tcp, null, tcp.port, true) as SSLSocket
        s.useClientMode = client
        if (!client) s.needClientAuth = true
        s.enabledProtocols = arrayOf("TLSv1.3")
        s.startHandshake()
        return s
    }
}
