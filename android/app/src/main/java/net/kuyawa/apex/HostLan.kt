package net.kuyawa.apex

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONObject
import java.net.DatagramPacket
import java.net.Inet4Address
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.MulticastSocket
import java.net.NetworkInterface
import java.net.SocketAddress
import java.net.SocketException
import java.net.SocketTimeoutException
import java.util.Collections
import java.util.UUID
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Host-owned Local Messenger transport. Every Messenger on the same Wi-Fi is a peer
 * in the fixed multicast group; there is no account, URL, server, or offline queue.
 */
object HostLan {
    private const val GROUP_ADDRESS = "239.255.42.99"
    private const val PORT = 42420
    private const val PROTOCOL = "apex-messenger"
    private const val PROTOCOL_VERSION = 1
    private const val MAX_MESSAGE_CHARS = 1000

    var version by mutableStateOf(0L)
        private set
    var messages by mutableStateOf<List<String>>(emptyList())
        private set
    var peers by mutableStateOf<List<String>>(emptyList())
        private set
    var mine by mutableStateOf<List<Boolean>>(emptyList())
        private set
    var notice by mutableStateOf<String?>(null)
        private set

    private val mainHandler = Handler(Looper.getMainLooper())
    @Volatile private var appContext: Context? = null
    private var generation = 0L
    private var session: LanSession? = null

    fun attachContext(context: Context) {
        appContext = context.applicationContext
    }

    private fun preferences(): android.content.SharedPreferences? =
        appContext?.getSharedPreferences("apex.lan-profile", Context.MODE_PRIVATE)

    fun profileName(): String =
        preferences()?.getString("name", "")?.trim().orEmpty()

    fun saveProfileName(raw: String): Boolean {
        val clean = raw.trim().replace(Regex("\\s+"), " ")
        if (clean.isEmpty() || clean.length > 32) return false
        return preferences()?.edit()?.putString("name", clean)?.commit() == true
    }

    fun start(context: Context, room: String) {
        if (session?.room == room) return
        stop()
        generation += 1
        val myGeneration = generation
        messages = emptyList()
        peers = emptyList()
        mine = emptyList()
        version += 1
        notice = null
        try {
            val created = LanSession(context.applicationContext, room, myGeneration)
            session = created
            created.start()
            created.publish()
        } catch (error: Exception) {
            notice = "Local network unavailable: ${error.message ?: "Unknown error"}"
            session = null
            version += 1
        }
    }

    fun stop() {
        generation += 1
        val old = session
        session = null
        old?.close()
        messages = emptyList()
        peers = emptyList()
        mine = emptyList()
        version += 1
    }

    fun send(text: String): Boolean {
        val active = session ?: return false
        if (text.trim().isEmpty() || text.codePointCount(0, text.length) > MAX_MESSAGE_CHARS) return false
        notice = null
        active.enqueue(text)
        return true
    }

    internal fun publishSnapshot(
        sourceGeneration: Long,
        nextMessages: List<String>,
        nextPeers: List<String>,
        nextMine: List<Boolean>,
    ) {
        mainHandler.post {
            if (sourceGeneration != generation) return@post
            if (nextMessages == messages && nextPeers == peers && nextMine == mine) return@post
            messages = nextMessages
            peers = nextPeers
            mine = nextMine
            version += 1
        }
    }

    private class LanSession(
        private val context: Context,
        val room: String,
        private val sourceGeneration: Long,
    ) {
        private val lock = Any()
        private val running = AtomicBoolean(true)
        private val instanceId = UUID.randomUUID().toString()
        private val displayName = buildDisplayName()
        private val socket: MulticastSocket
        private val multicastLock: WifiManager.MulticastLock?
        private val thread: Thread

        private val names = HashMap<String, String>()
        private val lastSeen = HashMap<String, Long>()
        private val addresses = HashMap<String, InetSocketAddress>()
        private val sendExecutor = Executors.newSingleThreadExecutor()
        private val messageList = ArrayList<String>()
        private val messageMine = ArrayList<Boolean>()
        private val seenMessages = HashSet<String>()
        private var nextMessage = 0L

        init {
            val wifi = context.getSystemService(Context.WIFI_SERVICE) as? WifiManager
            val multicast = wifi?.createMulticastLock("apex-messenger")?.apply {
                setReferenceCounted(false)
                acquire()
            }
            multicastLock = multicast
            val s = MulticastSocket(null as SocketAddress?)
            s.reuseAddress = true
            s.bind(InetSocketAddress(PORT))
            s.soTimeout = 250
            s.timeToLive = 1
            val group = InetAddress.getByName(GROUP_ADDRESS)
            val iface = chooseInterface(context)
            if (iface != null) {
                s.networkInterface = iface
                s.joinGroup(InetSocketAddress(group, PORT), iface)
            } else {
                s.joinGroup(group)
            }
            socket = s
            synchronized(lock) {
                names[instanceId] = displayName
                lastSeen[instanceId] = SystemClock.elapsedRealtime()
            }
            thread = Thread { receiveLoop() }.apply {
                name = "apex-lan"
                isDaemon = true
            }
        }

        fun start() { thread.start() }

        fun enqueue(text: String) {
            sendExecutor.execute {
                try {
                    sendNow(text)
                } catch (error: Exception) {
                    mainHandler.post {
                        HostLan.notice = "Could not send: ${error.message ?: "Unknown error"}"
                    }
                }
            }
        }

        private fun sendNow(text: String) {
            val mid: String
            synchronized(lock) {
                nextMessage += 1
                mid = "$instanceId:$nextMessage"
            }
            val packet = JSONObject()
                .put("proto", PROTOCOL)
                .put("v", PROTOCOL_VERSION)
                .put("kind", "message")
                .put("room", room)
                .put("id", instanceId)
                .put("name", displayName)
                .put("mid", mid)
                .put("text", text)
                .toString()
                .toByteArray(Charsets.UTF_8)
            val targets = synchronized(lock) { addresses.values.toList() }
            var accepted = false
            try {
                sendToGroup(packet)
                accepted = true
            } catch (_: Exception) { }
            for (target in targets) {
                try {
                    socket.send(DatagramPacket(packet, packet.size, target.address, target.port))
                    accepted = true
                } catch (_: Exception) { }
            }
            if (!accepted) throw SocketException("No route to Home")
            synchronized(lock) {
                messageList.add("$displayName: $text")
                messageMine.add(true)
                seenMessages.add(mid)
            }
            publish()
        }

        private fun receiveLoop() {
            val buffer = ByteArray(8192)
            var nextAnnounce = 0L
            while (running.get()) {
                val now = SystemClock.elapsedRealtime()
                if (now >= nextAnnounce) {
                    try { sendHello() } catch (_: Exception) { }
                    nextAnnounce = now + 2000
                }
                try {
                    val packet = DatagramPacket(buffer, buffer.size)
                    socket.receive(packet)
                    handle(packet)
                } catch (_: SocketTimeoutException) {
                    // Timeout is how we wake up to send presence periodically.
                } catch (error: SocketException) {
                    if (running.get()) HostLan.notice = "Local network stopped: ${error.message ?: "socket closed"}"
                    break
                } catch (_: Exception) {
                    // Ignore malformed or transient packets and keep listening.
                }
                prune()
            }
            try { sendBye() } catch (_: Exception) { }
        }

        private fun presenceBytes(kind: String, direct: Boolean = false): ByteArray =
            JSONObject()
                .put("proto", PROTOCOL)
                .put("v", PROTOCOL_VERSION)
                .put("kind", kind)
                .put("room", room)
                .put("id", instanceId)
                .put("name", displayName)
                .apply { if (direct) put("direct", true) }
                .toString()
                .toByteArray(Charsets.UTF_8)

        private fun sendHello() { sendPresence("hello") }

        private fun sendBye() { sendPresence("bye") }

        private fun sendPresence(kind: String) {
            if (running.get()) sendToGroup(presenceBytes(kind))
        }

        private fun sendHelloReply(to: InetSocketAddress) {
            val bytes = presenceBytes("hello", direct = true)
            socket.send(DatagramPacket(bytes, bytes.size, to.address, to.port))
        }

        private fun sendToGroup(bytes: ByteArray) {
            val group = InetAddress.getByName(GROUP_ADDRESS)
            socket.send(DatagramPacket(bytes, bytes.size, group, PORT))
        }

        private fun handle(packet: DatagramPacket) {
            val parsed = try {
                JSONObject(String(packet.data, packet.offset, packet.length, Charsets.UTF_8))
            } catch (_: Exception) { return }
            if (parsed.optString("proto") != PROTOCOL || parsed.optInt("v") != PROTOCOL_VERSION) return
            if (parsed.optString("room") != room) return
            val sender = parsed.optString("id")
            val senderName = parsed.optString("name")
            if (sender.isEmpty() || sender == instanceId) return
            val now = SystemClock.elapsedRealtime()
            val kind = parsed.optString("kind")
            val from = packet.address?.let { InetSocketAddress(it, packet.port) }
            var changed = false
            when (kind) {
                "hello" -> {
                    synchronized(lock) {
                        changed = upsertPeerLocked(sender, senderName, now, from)
                    }
                    if (!parsed.optBoolean("direct", false) && from != null) {
                        try { sendHelloReply(from) } catch (_: Exception) { }
                    }
                }
                "message" -> {
                    val text = parsed.optString("text")
                    val mid = parsed.optString("mid")
                    if (text.isEmpty() || mid.isEmpty() || text.codePointCount(0, text.length) > MAX_MESSAGE_CHARS) return
                    val senderDisplay = senderName.trim().ifEmpty { "Device" }
                    synchronized(lock) {
                        if (!seenMessages.add(mid)) return
                        upsertPeerLocked(sender, senderDisplay, now, from)
                        messageList.add("$senderDisplay: $text")
                        messageMine.add(false)
                        changed = true
                    }
                }
                "bye" -> {
                    synchronized(lock) {
                        if (lastSeen.remove(sender) != null) {
                            names.remove(sender)
                            addresses.remove(sender)
                            changed = true
                        }
                    }
                }
            }
            if (changed) publish()
        }

        private fun upsertPeerLocked(
            id: String,
            name: String,
            now: Long,
            address: InetSocketAddress?,
        ): Boolean {
            val clean = name.trim().ifEmpty { "Device" }.take(64)
            val changed = names[id] != clean || addresses[id] != address
            names[id] = clean
            lastSeen[id] = now
            if (address != null) addresses[id] = address
            return changed
        }

        private fun prune() {
            val cutoff = SystemClock.elapsedRealtime() - 7000L
            var changed = false
            synchronized(lock) {
                val stale = lastSeen.filter { it.key != instanceId && it.value < cutoff }.keys.toList()
                for (id in stale) {
                    lastSeen.remove(id)
                    names.remove(id)
                    addresses.remove(id)
                    changed = true
                }
            }
            if (changed) publish()
        }

        fun publish() {
            val snapshotMessages: List<String>
            val snapshotPeers: List<String>
            val snapshotMine: List<Boolean>
            synchronized(lock) {
                snapshotMessages = messageList.toList()
                snapshotMine = messageMine.toList()
                val own = names[instanceId]
                snapshotPeers = buildList {
                    if (own != null) add("$own (you)")
                    addAll(names.filterKeys { it != instanceId }.values.sorted())
                }
            }
            HostLan.publishSnapshot(sourceGeneration, snapshotMessages, snapshotPeers, snapshotMine)
        }

        fun close() {
            if (!running.getAndSet(false)) return
            try { sendBye() } catch (_: Exception) { }
            try { socket.close() } catch (_: Exception) { }
            try { thread.join(800) } catch (_: InterruptedException) { Thread.currentThread().interrupt() }
            try { sendExecutor.shutdownNow() } catch (_: Exception) { }
            try { multicastLock?.release() } catch (_: Exception) { }
        }

        private fun buildDisplayName(): String {
            val saved = HostLan.profileName()
            if (saved.isNotEmpty()) return saved
            val model = Build.MODEL?.trim().orEmpty()
            return model.ifEmpty { "Android" }
        }

        private fun chooseInterface(context: Context): NetworkInterface? {
            return try {
                val cm = context.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager
                if (cm != null) {
                    val wifiNetwork = cm.allNetworks.firstOrNull { network ->
                        cm.getNetworkCapabilities(network)
                            ?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true
                    }
                    val name = wifiNetwork?.let { cm.getLinkProperties(it)?.interfaceName }
                    if (!name.isNullOrEmpty()) NetworkInterface.getByName(name)?.let { return it }
                }
                val candidates = Collections.list(NetworkInterface.getNetworkInterfaces()).filter {
                    it.isUp && it.supportsMulticast() && !it.isLoopback
                }
                candidates.firstOrNull { it.name.startsWith("wlan") } ?: candidates.firstOrNull { iface ->
                    Collections.list(iface.inetAddresses).any { it is Inet4Address && it.isSiteLocalAddress }
                }
            } catch (_: Exception) { null }
        }
    }
}
