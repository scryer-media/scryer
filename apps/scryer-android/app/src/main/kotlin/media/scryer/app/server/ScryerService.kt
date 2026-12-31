package media.scryer.app.server

import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import java.io.File
import java.io.IOException
import java.security.GeneralSecurityException
import java.security.SecureRandom
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import media.scryer.app.ScryerApplication
import media.scryer.app.BuildConfig
import media.scryer.app.core.Addresses
import media.scryer.app.core.CrashBackoff
import media.scryer.app.core.DeviceSecret
import media.scryer.app.core.StorageRoots

/**
 * Runs the Scryer server as a child process for as long as the person wants
 * it running, in the foreground, and keeps the shared model current.
 */
class ScryerService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private val worker = Executors.newSingleThreadExecutor { Thread(it, "scryer-service").apply { isDaemon = true } }
    private val prober = Executors.newSingleThreadExecutor { Thread(it, "scryer-probe").apply { isDaemon = true } }
    private lateinit var app: ScryerApplication
    private lateinit var multicast: MulticastHold
    private var process: ServerProcess? = null
    private var generation = 0
    private var stopping = false

    /** A start asked for while a stop is still finishing; honoured once it has. */
    private var startAfterStop = false
    private var readyAt = 0L
    private val backoff = CrashBackoff()
    private val restart = Runnable { begin() }
    private val logTail = ArrayDeque<String>()

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        app = ScryerApplication.of(this)
        multicast = MulticastHold(app)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                requestStop()
                return START_NOT_STICKY
            }
            ACTION_START -> Unit
            ACTION_PROBE -> {
                if (!app.model.state.running) {
                    stopSelf(startId)
                    return START_NOT_STICKY
                }
                if (app.model.state.ready) probeNetwork(generation)
                return START_STICKY
            }
            // Android brought the service back after ending it.
            null -> if (!app.settings.wantsRunning) {
                stopSelf(startId)
                return START_NOT_STICKY
            }
            else -> {
                stopSelf(startId)
                return START_NOT_STICKY
            }
        }
        goForeground()
        if (app.model.state.phase == Phase.STOPPING) {
            startAfterStop = true
        } else if (!app.model.state.running) {
            startFresh()
        }
        return START_STICKY
    }

    private fun goForeground() {
        val phase = app.model.state.phase
        val notification = Notifications.foreground(this, phase)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(Notifications.ID_SERVER, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        } else {
            startForeground(Notifications.ID_SERVER, notification)
        }
    }

    private fun startFresh() {
        app.settings.wantsRunning = true
        backoff.reset()
        begin()
    }

    private fun begin() {
        main.removeCallbacks(restart)
        stopping = false
        readyAt = 0
        val run = ++generation
        setState { ServerState(phase = Phase.STARTING, fault = it.fault) }
        worker.execute {
            val started = try {
                Result.success(launch())
            } catch (error: IOException) {
                Result.failure(error)
            } catch (error: GeneralSecurityException) {
                Result.failure(error)
            } catch (error: SecurityException) {
                Result.failure(error)
            }
            main.post { attach(run, started) }
        }
    }

    /** Builds the environment and starts the binary. Runs on the worker thread. */
    private fun launch(): Process {
        val binary = File(applicationInfo.nativeLibraryDir, BINARY)
        if (!binary.canExecute()) throw MissingBinaryException()
        val data = File(filesDir, "data")
        if (!data.isDirectory && !data.mkdirs()) throw IOException("cannot create the data folder")
        val builder = ProcessBuilder(binary.path, "--data-dir", data.path, "--port", PORT.toString()).directory(filesDir)
        val env = builder.environment()
        env["HOME"] = filesDir.path
        env["TMPDIR"] = cacheDir.path
        env["SCRYER_OPEN_BROWSER"] = "false"
        val secret = DeviceSecret.generate(SecureRandom()::nextBytes)
        env[DeviceSecret.ENVIRONMENT] = secret
        app.model.deviceSecret = secret
        env[ALLOCATOR_ENVIRONMENT] = ALLOCATOR_SETTINGS
        // A server built without optimisation uses deeper stacks than its threads get by default.
        if (BuildConfig.DEBUG) env[STACK_ENVIRONMENT] = DEBUG_STACK_BYTES
        env["SSL_CERT_FILE"] = TrustStore.snapshot(filesDir).toString()
        StorageRoots.encode(Storage.roots(this)).takeIf { it.isNotEmpty() }?.let { env[StorageRoots.ENVIRONMENT] = it }
        return builder.start()
    }

    /**
     * Ends a child nobody will supervise. A launch can finish after
     * [onDestroy] has shut the worker down; the child is then ended here.
     */
    private fun discard(child: Process) {
        try {
            worker.execute { child.destroyForcibly() }
        } catch (_: RejectedExecutionException) {
            child.destroyForcibly()
        }
    }

    private fun attach(run: Int, started: Result<Process>) {
        if (run != generation) {
            started.getOrNull()?.let(::discard)
            return
        }
        val child = started.getOrElse { error ->
            fail(
                when (error) {
                    is MissingBinaryException -> ServerFault.MissingBinary
                    is GeneralSecurityException -> ServerFault.Certificates
                    else -> ServerFault.StartFailed
                },
            )
            return
        }
        if (stopping) {
            discard(child)
            finishStopped()
            return
        }
        val supervised = ServerProcess(child, object : ServerProcess.Events {
            override fun onLog(line: String) {
                synchronized(logTail) {
                    logTail.addLast(line)
                    while (logTail.size > LOG_TAIL) logTail.removeFirst()
                }
            }

            override fun onExit(status: Int) {
                main.post { if (run == generation) exited(status) }
            }
        })
        process = supervised
        supervised.start()
        awaitReady(run, supervised)
    }

    /**
     * Waits for this run's own process to say it holds its address, then asks
     * the health route until it answers. Another program on that address is
     * never taken for the server, so it is never handed the device secret. The
     * wait ends when the process does or when this run is over, so it needs no
     * limit of its own.
     */
    private fun awaitReady(run: Int, supervised: ServerProcess) {
        prober.execute {
            while (supervised.alive && run == generation) {
                if (supervised.bound && Probe.healthy(PORT)) {
                    val network = Probe.networkOrigin(PORT)
                    main.post { if (run == generation && !stopping) ready(network) }
                    return@execute
                }
                try {
                    Thread.sleep(HEALTH_INTERVAL_MS)
                } catch (_: InterruptedException) {
                    Thread.currentThread().interrupt()
                    return@execute
                }
            }
        }
    }

    private fun ready(networkOrigin: String?) {
        readyAt = SystemClock.elapsedRealtime()
        setState { ServerState(phase = Phase.RUNNING, origin = Addresses.origin(HOST, PORT), networkOrigin = networkOrigin) }
    }

    /** Looks again for an address other devices can use; the person may have changed who can reach Scryer. */
    private fun probeNetwork(run: Int) {
        try {
            prober.execute {
                val network = Probe.networkOrigin(PORT)
                main.post {
                    if (run == generation && app.model.state.ready) setState { it.copy(networkOrigin = network) }
                }
            }
        } catch (_: RejectedExecutionException) {
            // The service is going away.
        }
    }

    private fun exited(status: Int) {
        process = null
        if (stopping) {
            finishStopped()
            return
        }
        if (status == RESTART_REQUESTED_STATUS) {
            // The server asked to be started again, to apply a saved setting. Not a failure.
            setState { ServerState(phase = Phase.RESTARTING, restartInMs = 0) }
            main.post(restart)
            return
        }
        val healthy = readyAt > 0 && SystemClock.elapsedRealtime() - readyAt >= CrashBackoff.HEALTHY_RUN_MS
        val delay = backoff.onUnexpectedExit(healthy)
        if (delay == null) {
            fail(ServerFault.GaveUp(status))
            return
        }
        setState { ServerState(phase = Phase.RESTARTING, fault = ServerFault.Exited(status), restartInMs = delay) }
        main.postDelayed(restart, delay)
    }

    private fun requestStop() {
        startAfterStop = false
        app.settings.wantsRunning = false
        main.removeCallbacks(restart)
        stopping = true
        val running = process
        if (running == null) {
            if (app.model.state.phase == Phase.STARTING) {
                setState { ServerState(phase = Phase.STOPPING) }
            } else {
                finishStopped()
            }
            return
        }
        setState { ServerState(phase = Phase.STOPPING) }
        worker.execute { running.terminate(GRACE_MS) }
    }

    private fun finishStopped() {
        generation++
        app.model.update { ServerState(phase = Phase.STOPPED) }
        if (startAfterStop) {
            startAfterStop = false
            startFresh()
            return
        }
        shutDown()
    }

    private fun fail(fault: ServerFault) {
        generation++
        val log = synchronized(logTail) { logTail.toList() }.takeLast(LOG_SHOWN)
        app.model.update { ServerState(phase = Phase.FAILED, fault = fault, recentLog = log) }
        shutDown()
    }

    /** Changes the state and brings the ongoing notification in line with it. */
    private fun setState(transform: (ServerState) -> ServerState) {
        val before = app.model.state.phase
        app.model.update(transform)
        val after = app.model.state.phase
        if (after != before) Notifications.update(this, after)
    }

    private fun shutDown() {
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        main.removeCallbacks(restart)
        generation++
        process?.let { running -> worker.execute { running.terminate(GRACE_MS) } }
        process = null
        if (app.model.state.phase != Phase.FAILED) app.model.update { ServerState(phase = Phase.STOPPED) }
        multicast.close()
        worker.shutdown()
        prober.shutdownNow()
        super.onDestroy()
    }

    private class MissingBinaryException : IOException("missing binary")

    companion object {
        /**
         * The server's allocator reads this at start. Without its purge
         * thread it keeps every page it has ever used, and it opens four
         * pools per core where a TV box's few cores need one each: measured
         * on a 4-core device, about 320 MB resident fell to about 200 MB.
         */
        const val ALLOCATOR_ENVIRONMENT = "_RJEM_MALLOC_CONF"
        /** The status a server exits with when it wants the app to start it again. */
        const val RESTART_REQUESTED_STATUS = 75
        const val STACK_ENVIRONMENT = "RUST_MIN_STACK"
        const val DEBUG_STACK_BYTES = "16777216"
        const val ALLOCATOR_SETTINGS = "background_thread:true,narenas:4"

        const val HOST = "127.0.0.1"
        const val PORT = 8080
        private const val BINARY = "libscryer.so"
        private const val ACTION_START = "media.scryer.app.action.START"
        private const val ACTION_STOP = "media.scryer.app.action.STOP"
        private const val ACTION_PROBE = "media.scryer.app.action.PROBE"
        private const val GRACE_MS = 25_000L
        private const val HEALTH_INTERVAL_MS = 500L
        private const val LOG_TAIL = 400
        private const val LOG_SHOWN = 40

        fun start(context: Context) {
            context.startForegroundService(Intent(context, ScryerService::class.java).setAction(ACTION_START))
        }

        fun stop(context: Context) {
            context.startService(Intent(context, ScryerService::class.java).setAction(ACTION_STOP))
        }

        /** Asks a running service to look again for the address other devices can use. */
        fun probe(context: Context) {
            context.startService(Intent(context, ScryerService::class.java).setAction(ACTION_PROBE))
        }
    }
}
