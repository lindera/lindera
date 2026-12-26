package dev.lindera.example

import java.io.File
import java.io.FilterInputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.zip.ZipInputStream

/**
 * A dictionary of a release of Lindera, downloaded when it is first needed and then kept on the
 * device.
 *
 * @param directory where the dictionary is kept, which has nothing else
 * @param url the archive of the dictionary, such as
 *   `https://github.com/lindera/lindera/releases/download/v1.2.3/lindera-ipadic-1.2.3.zip`
 */
class DictionaryStore(private val directory: File, private val url: String) {
    /** The name of the archive has the version: another version of the app gets its own. */
    private val dictionary = directory.resolve(url.substringAfterLast('/').removeSuffix(".zip"))

    /**
     * The directory of the dictionary, for `Dictionary.load`. It downloads the dictionary when it
     * is not there: not to be called on the main thread.
     *
     * @param progress called during a download, with the part that is there, from 0 to 1
     * @throws IOException if the download fails: it starts anew the next time
     */
    fun load(progress: (Float) -> Unit): File {
        if (!dictionary.exists()) {
            // What is there is of another version, or of a download that broke off.
            directory.deleteRecursively()
            val part = directory.resolve("part")
            download(progress) { archive -> unzip(archive, part) }
            // The archive has one directory. It gets its name when it is complete.
            val files = part.listFiles().orEmpty()
            if (files.size != 1 || !files[0].renameTo(dictionary)) {
                throw IOException("$url is not a dictionary")
            }
            part.delete()
        }
        return dictionary
    }

    /** Removes the dictionary, which [load] then downloads again. */
    fun remove() {
        directory.deleteRecursively()
    }

    private fun download(progress: (Float) -> Unit, read: (InputStream) -> Unit) {
        val connection = URL(url).openConnection() as HttpURLConnection
        connection.connectTimeout = TIMEOUT
        connection.readTimeout = TIMEOUT
        try {
            if (connection.responseCode != HttpURLConnection.HTTP_OK) {
                throw IOException("$url: HTTP status ${connection.responseCode}")
            }
            val length = connection.contentLengthLong
            var done = 0L
            val input =
                object : FilterInputStream(connection.inputStream) {
                    override fun read(buffer: ByteArray, offset: Int, size: Int): Int {
                        val count = super.read(buffer, offset, size)
                        if (count > 0 && length > 0) {
                            done += count
                            progress(done.toFloat() / length)
                        }
                        return count
                    }
                }
            input.use(read)
        } finally {
            connection.disconnect()
        }
    }

    companion object {
        /** How long to wait for a connection, and then for the next bytes, in milliseconds. */
        private const val TIMEOUT = 30_000

        /**
         * Writes the files of an archive to a directory.
         *
         * @throws IOException if the archive breaks off, or names a file outside of the directory
         */
        fun unzip(archive: InputStream, directory: File) {
            val root = directory.canonicalFile
            val zip = ZipInputStream(archive)
            while (true) {
                val entry = zip.nextEntry ?: break
                val file = root.resolve(entry.name).canonicalFile
                if (!file.startsWith(root)) {
                    throw IOException("${entry.name} is outside of the directory")
                }
                if (entry.isDirectory) {
                    file.mkdirs()
                } else {
                    file.parentFile?.mkdirs()
                    file.outputStream().use { zip.copyTo(it) }
                }
            }
        }
    }
}
