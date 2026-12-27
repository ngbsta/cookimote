// The empty app that shows whether an Android app of our own could be built on what is there: the screens and the core stay as they are, and only what a platform brings is here
// (docs/layers.md, shells/app.js). It belongs to the tests and to nothing that anybody installs.
package test.cookimote.shell

import android.app.Activity
import android.os.Bundle
import android.util.Base64
import android.util.Log
import android.view.HapticFeedbackConstants
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewAssetLoader
import org.json.JSONObject
import java.io.DataInputStream
import java.io.IOException
import java.net.Socket
import java.net.URI
import java.util.concurrent.ConcurrentHashMap
import javax.net.ssl.SSLSocketFactory
import kotlin.random.Random

class Shell : Activity() {
    private lateinit var web: WebView
    private val lines = ConcurrentHashMap<Int, Line>()
    private val kept by lazy { getSharedPreferences("small", MODE_PRIVATE) }

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        WebView.setWebContentsDebuggingEnabled(true)
        val page = WebViewAssetLoader.Builder().addPathHandler("/") { file(it) }.build()
        web = WebView(this)
        web.settings.javaScriptEnabled = true
        web.settings.domStorageEnabled = true
        web.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(v: WebView, r: WebResourceRequest) = page.shouldInterceptRequest(r.url)
        }
        web.addJavascriptInterface(this, "App")
        setContentView(web)
        web.loadUrl("https://appassets.androidplatform.net/")
    }

    // ---- the address of the page ----
    private fun file(path: String): WebResourceResponse? = when (path) {
        "" -> WebResourceResponse("text/html", "utf-8", assets.open("app.html"))
        "kept.js" -> {
            val all = kept.all.entries.joinToString(",") { "${JSONObject.quote(it.key)}:${it.value}" }
            WebResourceResponse("text/javascript", "utf-8", "window.KEPT = {$all};".byteInputStream())
        }
        else -> null
    }

    // ---- what the page asks for ----
    @JavascriptInterface
    fun tell(text: String) {
        val v = JSONObject(text)
        val id = v.optInt("id")
        when (v.getString("t")) {
            // What the test says: where the introduction service is, and what the camera would have read.
            "open" -> lines[id] = Line(intent.getStringExtra("service") + v.getString("path")) { what, m -> say(JSONObject().put("t", "line").put("id", id).put("do", what).put("m", m)) }.also { it.start() }
            "say" -> lines[id]?.say(v.getString("m"))
            "close" -> lines.remove(id)?.close()
            "scan" -> say(JSONObject().put("t", "scan").put("v", intent.getStringExtra("invite") ?: ""))
            "keep" -> kept.edit().putString(v.getString("k"), if (v.isNull("v")) "null" else JSONObject.wrap(v.get("v")).let { if (it is String) JSONObject.quote(it) else it.toString() }).apply()
            "tick" -> runOnUiThread { web.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY) }
            "awake" -> runOnUiThread { if (v.optBoolean("v")) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) }
            "note" -> Log.i("shell", v.getString("v"))
        }
    }
    private fun say(v: JSONObject) = runOnUiThread { web.evaluateJavascript("fromApp($v)", null) }
}

/** A line to the introduction service. No page stands behind it, so it says of none where it comes from. */
class Line(address: String, private val heard: (String, String?) -> Unit) : Thread() {
    private val to = URI(address)
    @Volatile private var s: Socket? = null

    override fun run() {
        try {
            val safe = to.scheme == "wss"
            val port = if (to.port > 0) to.port else if (safe) 443 else 80
            val s = (if (safe) SSLSocketFactory.getDefault().createSocket(to.host, port) else Socket(to.host, port)).also { this.s = it }
            val key = Base64.encodeToString(Random.nextBytes(16), Base64.NO_WRAP)
            s.getOutputStream().write("GET ${to.path} HTTP/1.1\r\nHost: ${to.host}:$port\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: $key\r\nSec-WebSocket-Version: 13\r\n\r\n".toByteArray())
            val i = DataInputStream(s.getInputStream().buffered())
            if (" 101 " !in line(i)) throw IOException("not let in")
            while (line(i).isNotEmpty()) Unit
            heard("open", null)
            while (true) {
                val kind = i.readUnsignedByte() and 15
                val n = when (val n = i.readUnsignedByte()) { 126 -> i.readUnsignedShort(); 127 -> i.readLong().toInt(); else -> n }
                val b = ByteArray(n).also { i.readFully(it) }
                when (kind) { 1 -> heard("said", String(b)); 8 -> break; 9 -> put(10, b) }
            }
        } catch (e: IOException) {
            Log.i("shell", "the line broke: $e")
        }
        close()
        heard("closed", null)
    }
    private fun line(i: DataInputStream): String {
        val b = StringBuilder()
        while (true) { val c = i.readByte().toInt(); if (c == 10) return b.toString().trimEnd(); b.append(c.toChar()) }
    }
    fun say(m: String) = try { put(1, m.toByteArray()) } catch (e: IOException) { close() }
    @Synchronized private fun put(kind: Int, b: ByteArray) {
        val mask = Random.nextBytes(4)
        val head = byteArrayOf((128 or kind).toByte()) + if (b.size < 126) byteArrayOf((128 or b.size).toByte()) else byteArrayOf(254.toByte(), (b.size shr 8).toByte(), b.size.toByte())
        s?.getOutputStream()?.write(head + mask + ByteArray(b.size) { (b[it].toInt() xor mask[it % 4].toInt()).toByte() })
    }
    fun close() { try { s?.close() } catch (e: IOException) {} }
}
