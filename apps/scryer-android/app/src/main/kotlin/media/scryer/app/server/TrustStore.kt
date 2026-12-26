package media.scryer.app.server

import android.util.Base64
import java.io.File
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption
import java.security.GeneralSecurityException
import java.security.KeyStore
import javax.net.ssl.TrustManagerFactory
import javax.net.ssl.X509TrustManager

/**
 * Writes the roots Android trusts, user-added ones included, to a PEM bundle
 * the server reads through `SSL_CERT_FILE`. Rewritten at every start, so a
 * root the person adds or removes takes effect on the next start.
 */
object TrustStore {
    fun snapshot(directory: File): Path {
        val factory = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm())
        factory.init(null as KeyStore?)
        val bundle = directory.toPath().resolve("android-roots.pem")
        val temporary = Files.createTempFile(directory.toPath(), "roots-", ".tmp")
        try {
            var count = 0
            Files.newOutputStream(temporary).use { out ->
                for (manager in factory.trustManagers) {
                    if (manager !is X509TrustManager) continue
                    for (cert in manager.acceptedIssuers) {
                        out.write("-----BEGIN CERTIFICATE-----\n".toByteArray(Charsets.US_ASCII))
                        out.write(Base64.encode(cert.encoded, Base64.DEFAULT))
                        out.write("-----END CERTIFICATE-----\n".toByteArray(Charsets.US_ASCII))
                        count++
                    }
                }
            }
            if (count == 0) throw GeneralSecurityException("No trusted issuers")
            return Files.move(temporary, bundle, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
        } finally {
            Files.deleteIfExists(temporary)
        }
    }
}
