package app.reclamation.spike;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.MediaStore;
import android.util.Log;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import androidx.core.content.FileProvider;

import org.json.JSONObject;

import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Tiny Android shell. Camera bytes are never handled on the UI thread.
 * A half-finished photo is finished in the background, or skipped, so a
 * relaunch cannot sit forever on the last capture.
 */
public class MainActivity extends Activity {
    static final String TAG = "ReclamationSpike";
    private static final int REQ_CAMERA = 1001;
    private static final int REQ_PERM = 42;
    private static final int SAVE_TIMEOUT_SEC = 20;
    private static final int MAX_SAVE_ATTEMPTS = 2;

    private final ExecutorService io = Executors.newSingleThreadExecutor();
    private final ExecutorService savePool = Executors.newSingleThreadExecutor();
    private final AtomicBoolean saveQueued = new AtomicBoolean(false);
    private final List<String> pendingJs = new ArrayList<>();

    private WebView webView;
    private String phase = "";
    private boolean pageReady;
    private boolean coreReady;
    private boolean resultDelivered;
    private boolean waitingForCamera;
    private boolean safeMode;
    private boolean phaseStarted;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        installCrashHandler();
        safeMode = noteLaunchAndMaybeSafeMode();
        if (getIntent() != null && getIntent().getStringExtra("phase") != null) {
            phase = getIntent().getStringExtra("phase");
        }
        note("onCreate phase=" + phase + " safe=" + safeMode);

        webView = new WebView(this);
        setContentView(webView);
        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setBlockNetworkLoads(true);
        settings.setAllowFileAccess(false);
        settings.setDomStorageEnabled(false);
        WebView.setWebContentsDebuggingEnabled(true);
        webView.setWebViewClient(new LocalClient());
        webView.addJavascriptInterface(new Bridge(), "Reclamation");
        webView.loadDataWithBaseURL("https://spike.local/", readAsset("index.html"), "text/html", "utf-8", null);

        // Opening the database and any leftover photo stay off this thread.
        io.execute(this::openCore);
    }

    private void openCore() {
        long started = android.os.SystemClock.elapsedRealtime();
        File dir = getFilesDir();
        File map = new File(dir, "map.mbtiles");
        copyAssetIfNeeded("map.mbtiles", map);
        String opened;
        try {
            opened = Core.nativeOpen(dir.getAbsolutePath(), "android-phone", map.getAbsolutePath());
        } catch (Throwable err) {
            note("SPIKE_CORE_FAIL " + err);
            showStatus("The notes could not be opened. You can still share the log.");
            return;
        }
        long ms = android.os.SystemClock.elapsedRealtime() - started;
        note("SPIKE_CORE_READY " + ms + "ms " + opened);
        coreReady = true;
        runJs("if (window.onCoreReady) onCoreReady();");
        if (safeMode) {
            discardPending("Safe mode: a photo that did not finish was skipped so the app could open.");
            note("SPIKE_SAFE_MODE");
        } else if (!"camera".equals(phase) && !"save-large".equals(phase)) {
            resumeLeftoverPhoto();
        }
        runOnUiThread(this::startPhaseIfReady);
    }

    @Override
    protected void onResume() {
        super.onResume();
        // onActivityResult is delivered before onResume when the camera
        // returns, including after the process was killed.
        webView.postDelayed(this::resumeIfNoCameraResult, 400);
    }

    private void resumeIfNoCameraResult() {
        if (waitingForCamera || resultDelivered || safeMode || !coreReady) return;
        if ("camera".equals(phase) && !pendingFile().isFile()) return;
        resumeLeftoverPhoto();
    }

    @Override
    protected void onDestroy() {
        note("SPIKE_DESTROY");
        super.onDestroy();
    }

    private void startPhaseIfReady() {
        if (!pageReady || !coreReady || phaseStarted) return;
        phaseStarted = true;
        if ("camera".equals(phase)) {
            // A recreated activity already has the capture file. Do not open
            // the camera again; the result handler saves the picture.
            if (!pendingFile().isFile()) ensureCamera();
            return;
        }
        if ("save-large".equals(phase)) {
            File extra = null;
            if (getIntent() != null && getIntent().getStringExtra("photo") != null) {
                extra = new File(getIntent().getStringExtra("photo"));
            }
            File fallback = new File(getExternalFilesDir(null), "large.jpg");
            File source = extra != null && extra.isFile() ? extra : fallback;
            if (!source.isFile()) {
                note("SPIKE_SAVE_SKIP missing large photo");
                showStatus("The large test photo was not on this phone.");
                return;
            }
            try {
                writePending(source, ensureProject(), "result", 0);
            } catch (Exception err) {
                note("SPIKE_SAVE_SKIP " + err);
                return;
            }
            enqueueSave();
            return;
        }
        if (phase != null && !phase.isEmpty()) {
            runJs("runAuto(" + JSONObject.quote(phase) + ");");
        }
    }

    private void ensureCamera() {
        if (!coreReady) {
            showStatus("Still opening your notes. Try the photo again in a moment.");
            return;
        }
        if (safeMode) {
            showStatus("Safe mode is on, so the camera was not opened.");
            return;
        }
        if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{Manifest.permission.CAMERA}, REQ_PERM);
            return;
        }
        launchCamera();
    }

    private void launchCamera() {
        try {
            File dir = new File(getCacheDir(), "captures");
            if (!dir.isDirectory() && !dir.mkdirs()) {
                note("SPIKE_CAMERA_MISSING could not make captures folder");
                return;
            }
            File dest = new File(dir, "capture-" + System.currentTimeMillis() + ".jpg");
            String project = ensureProject();
            writePending(dest, project, "awaiting", 0);
            Uri uri = FileProvider.getUriForFile(this, getPackageName() + ".fileprovider", dest);
            Intent intent = new Intent(MediaStore.ACTION_IMAGE_CAPTURE);
            intent.putExtra(MediaStore.EXTRA_OUTPUT, uri);
            intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_READ_URI_PERMISSION);
            intent.setClipData(android.content.ClipData.newRawUri("photo", uri));
            for (ResolveInfo info : getPackageManager().queryIntentActivities(intent, PackageManager.MATCH_DEFAULT_ONLY)) {
                grantUriPermission(info.activityInfo.packageName, uri,
                        Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_READ_URI_PERMISSION);
            }
            waitingForCamera = true;
            startActivityForResult(intent, REQ_CAMERA);
            note("SPIKE_CAMERA_INTENT " + dest.getAbsolutePath());
        } catch (Exception err) {
            note("SPIKE_CAMERA_MISSING " + err);
            showStatus("The camera could not be opened.");
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(requestCode, permissions, results);
        if (requestCode == REQ_PERM && results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED) {
            launchCamera();
        } else if (requestCode == REQ_PERM) {
            note("SPIKE_CAMERA_DENIED");
            showStatus("Camera permission was not granted.");
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQ_CAMERA) return;
        waitingForCamera = false;
        resultDelivered = true;
        note("SPIKE_CAMERA_RESULT " + resultCode);
        if (resultCode != RESULT_OK) {
            discardPending("The photo was not kept.");
            return;
        }
        final Uri returned = data != null ? data.getData() : null;
        io.execute(() -> acceptCameraResult(returned));
    }

    private void acceptCameraResult(Uri returned) {
        try {
            JSONObject pending = readPending();
            File dest = pending != null ? new File(pending.optString("path")) : null;
            if (dest == null || !looksComplete(dest)) {
                if (returned != null) {
                    if (dest == null) {
                        dest = new File(getCacheDir(), "captures/capture-return.jpg");
                        File parent = dest.getParentFile();
                        if (parent != null) parent.mkdirs();
                    }
                    copyUri(returned, dest);
                }
            }
            if (dest == null || !looksComplete(dest)) {
                discardPending("The photo came back empty, so it was not saved.");
                return;
            }
            String project = pending != null ? pending.optString("project") : "";
            int attempts = pending != null ? pending.optInt("attempts") : 0;
            writePending(dest, project, "result", attempts);
            enqueueSave();
        } catch (Exception err) {
            note("SPIKE_CAMERA_SAVE_FAIL " + err);
            discardPending("The photo could not be saved.");
        }
    }

    private void resumeLeftoverPhoto() {
        if (waitingForCamera || safeMode || saveQueued.get()) return;
        JSONObject pending = readPending();
        if (pending == null) return;
        int attempts = pending.optInt("attempts");
        if (attempts >= MAX_SAVE_ATTEMPTS) {
            discardPending("A photo did not finish saving, so it was skipped.");
            return;
        }
        File file = new File(pending.optString("path"));
        if (!looksComplete(file)) {
            discardPending("A photo did not finish saving, so it was skipped.");
            return;
        }
        note("SPIKE_RESUME_PHOTO attempts=" + attempts);
        enqueueSave();
    }

    private void enqueueSave() {
        if (safeMode) {
            discardPending("Safe mode: a photo that did not finish was skipped so the app could open.");
            return;
        }
        if (!saveQueued.compareAndSet(false, true)) return;
        JSONObject pending = readPending();
        if (pending == null) {
            saveQueued.set(false);
            return;
        }
        int attempts = pending.optInt("attempts") + 1;
        File file = new File(pending.optString("path"));
        try {
            writePending(file, pending.optString("project"), "saving", attempts);
        } catch (Exception err) {
            note("SPIKE_SAVE_SKIP " + err);
            saveQueued.set(false);
            return;
        }
        if (attempts > MAX_SAVE_ATTEMPTS) {
            saveQueued.set(false);
            discardPending("A photo did not finish saving, so it was skipped.");
            return;
        }
        showStatus("Saving photo…");
        note("SPIKE_SAVING " + file.getName() + " attempt=" + attempts);
        final File source = file;
        final String project = pending.optString("project");
        io.execute(() -> {
            Future<String> job = savePool.submit(() -> Core.nativeSavePhotoFile(
                    source.getAbsolutePath(),
                    project == null || project.isEmpty() ? ensureProject() : project,
                    "Camera"));
            try {
                String saved = job.get(SAVE_TIMEOUT_SEC, TimeUnit.SECONDS);
                note("SPIKE_SAVE_OK " + saved);
                String sha = new JSONObject(saved).optString("sha256");
                if (sha == null || sha.isEmpty()) {
                    showStatus("The photo could not be saved.");
                } else {
                    runJs("showSavedPhoto(" + JSONObject.quote(sha) + ");");
                }
                clearPending();
                if (source.exists() && !source.delete()) {
                    note("could not delete " + source.getName());
                }
            } catch (TimeoutException err) {
                note("SPIKE_SAVE_TIMEOUT");
                showStatus("Saving the photo took too long, so it was skipped.");
                clearPending();
            } catch (Exception err) {
                note("SPIKE_SAVE_FAIL " + err);
                showStatus("The photo could not be saved.");
                clearPending();
            } finally {
                saveQueued.set(false);
            }
        });
    }

    private String ensureProject() {
        try {
            String created = Core.nativeCall(
                    "{\"id\":2,\"method\":\"create\",\"params\":{\"entity\":\"project\",\"fields\":{\"name\":\"Camera photo\",\"phase\":\"Planning\",\"site\":\"Site 1\"}}}");
            return new JSONObject(created).getJSONObject("result").getString("eid");
        } catch (Exception err) {
            note("SPIKE_CAMERA_PROJECT_FAIL " + err);
            return "";
        }
    }

    private void discardPending(String message) {
        clearPending();
        note("SPIKE_SAVE_SKIP " + message);
        showStatus(message);
    }

    private void clearPending() {
        File pending = pendingFile();
        if (pending.exists() && !pending.delete()) {
            note("could not delete pending-capture.json");
        }
    }

    private File pendingFile() {
        return new File(getFilesDir(), "pending-capture.json");
    }

    private JSONObject readPending() {
        File file = pendingFile();
        if (!file.isFile()) return null;
        try {
            return new JSONObject(readSmall(file));
        } catch (Exception err) {
            note("bad pending file " + err);
            clearPending();
            return null;
        }
    }

    private void writePending(File photo, String project, String state, int attempts) throws Exception {
        JSONObject obj = new JSONObject();
        obj.put("path", photo.getAbsolutePath());
        obj.put("project", project == null ? "" : project);
        obj.put("state", state);
        obj.put("attempts", attempts);
        writeSmall(pendingFile(), obj.toString());
    }

    private static boolean looksComplete(File file) {
        if (file == null || !file.isFile() || file.length() < 32 || file.length() > 40_000_000L) return false;
        try (RandomAccessFile raf = new RandomAccessFile(file, "r")) {
            int b0 = raf.read();
            int b1 = raf.read();
            int b2 = raf.read();
            if (b0 != 0xff || b1 != 0xd8 || b2 != 0xff) return false;
            long start = Math.max(0, file.length() - 65536);
            raf.seek(start);
            int prev = -1;
            int cur;
            while ((cur = raf.read()) >= 0) {
                if (prev == 0xff && cur == 0xd9) return true;
                prev = cur;
            }
            return false;
        } catch (Exception err) {
            return false;
        }
    }

    private void copyUri(Uri uri, File dest) throws Exception {
        File parent = dest.getParentFile();
        if (parent != null && !parent.isDirectory()) parent.mkdirs();
        try (InputStream in = getContentResolver().openInputStream(uri);
             OutputStream out = new FileOutputStream(dest)) {
            if (in == null) throw new IllegalStateException("empty camera result");
            byte[] buf = new byte[65536];
            long total = 0;
            int n;
            while ((n = in.read(buf)) >= 0) {
                total += n;
                if (total > 40_000_000L) throw new IllegalStateException("photo is too large");
                out.write(buf, 0, n);
            }
        }
    }

    private void shareLog() {
        try {
            String text = diagnostics();
            File out = new File(getCacheDir(), "reclamation-log.txt");
            writeSmall(out, text);
            Uri uri = FileProvider.getUriForFile(this, getPackageName() + ".fileprovider", out);
            Intent send = new Intent(Intent.ACTION_SEND);
            send.setType("text/plain");
            send.putExtra(Intent.EXTRA_SUBJECT, "Reclamation spike log");
            send.putExtra(Intent.EXTRA_TEXT, text);
            send.putExtra(Intent.EXTRA_STREAM, uri);
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            startActivity(Intent.createChooser(send, "Share log"));
            note("SPIKE_SHARE_LOG");
        } catch (Exception err) {
            note("SPIKE_SHARE_FAIL " + err);
            showStatus("The log could not be shared.");
        }
    }

    private String diagnostics() {
        String version = "unknown";
        long code = 0;
        try {
            PackageInfo info = getPackageManager().getPackageInfo(getPackageName(), 0);
            version = info.versionName;
            if (Build.VERSION.SDK_INT >= 28) code = info.getLongVersionCode();
            else code = info.versionCode;
        } catch (Exception ignored) {
            // The share text still includes the device lines below.
        }
        String crash = "";
        File crashFile = new File(getFilesDir(), "crash.txt");
        if (crashFile.isFile()) {
            try {
                crash = readSmall(crashFile);
            } catch (Exception err) {
                crash = "could not read crash.txt: " + err;
            }
        }
        StringBuilder body = new StringBuilder();
        body.append("Reclamation spike\n");
        body.append("version: ").append(version).append(" (").append(code).append(")\n");
        body.append("device: ").append(Build.MANUFACTURER).append(" ").append(Build.MODEL).append("\n");
        body.append("android: ").append(Build.VERSION.RELEASE).append(" (SDK ").append(Build.VERSION.SDK_INT).append(")\n");
        body.append("abi: ").append(Build.SUPPORTED_ABIS.length > 0 ? Build.SUPPORTED_ABIS[0] : "unknown").append("\n");
        body.append("safe mode: ").append(safeMode ? "yes" : "no").append("\n");
        body.append("ANR trace: not readable by the app\n");
        body.append("\n--- last crash ---\n");
        body.append(crash.isEmpty() ? "none\n" : crash);
        body.append("\n--- last log ---\n");
        body.append(tail(diagFile(), 200));
        return body.toString();
    }

    private boolean noteLaunchAndMaybeSafeMode() {
        File inflight = new File(getFilesDir(), "launch.inflight");
        File countFile = new File(getFilesDir(), "launch-crashes.txt");
        int crashes = 0;
        try {
            if (countFile.isFile()) crashes = Integer.parseInt(readSmall(countFile).trim());
        } catch (Exception ignored) {
            crashes = 0;
        }
        if (inflight.exists()) crashes += 1;
        try {
            writeSmall(countFile, Integer.toString(crashes));
            writeSmall(inflight, "starting");
        } catch (Exception err) {
            Log.e(TAG, "launch marker", err);
        }
        return crashes >= 2;
    }

    private void markLaunchReady() {
        File inflight = new File(getFilesDir(), "launch.inflight");
        if (inflight.exists() && !inflight.delete()) {
            note("could not clear launch marker");
        }
        try {
            writeSmall(new File(getFilesDir(), "launch-crashes.txt"), "0");
        } catch (Exception err) {
            note("could not reset crash count " + err);
        }
        note("SPIKE_LAUNCH_READY");
    }

    private void installCrashHandler() {
        Thread.UncaughtExceptionHandler previous = Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler((thread, err) -> {
            try {
                java.io.StringWriter sw = new java.io.StringWriter();
                err.printStackTrace(new java.io.PrintWriter(sw));
                writeSmall(new File(getFilesDir(), "crash.txt"), sw.toString());
                note("SPIKE_CRASH " + err);
            } catch (Exception ignored) {
                Log.e(TAG, "crash write", ignored);
            }
            if (previous != null) previous.uncaughtException(thread, err);
        });
    }

    private void showStatus(String text) {
        note("SPIKE_STATUS " + text);
        runJs("if (window.showStatus) showStatus(" + JSONObject.quote(text) + ");");
    }

    private void runJs(String js) {
        runOnUiThread(() -> {
            if (!pageReady || webView == null) pendingJs.add(js);
            else webView.evaluateJavascript(js, null);
        });
    }

    private void flushJs() {
        for (String js : pendingJs) webView.evaluateJavascript(js, null);
        pendingJs.clear();
    }

    private final class LocalClient extends WebViewClient {
        @Override
        public void onPageFinished(WebView view, String url) {
            pageReady = true;
            String js = "window.SPIKE_THUMB_BASE=" + JSONObject.quote("https://spike.local/photos/") + ";";
            view.evaluateJavascript(js, null);
            flushJs();
            markLaunchReady();
            note("SPIKE_PAGE " + phase);
            startPhaseIfReady();
        }

        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            Uri uri = request.getUrl();
            if (uri == null || "data".equals(uri.getScheme())) return null;
            if (!"spike.local".equals(uri.getHost())) {
                Log.w(TAG, "SPIKE_BLOCKED " + uri);
                return empty("text/plain");
            }
            String path = uri.getPath() == null ? "/" : uri.getPath();
            try {
                if ("/app.css".equals(path)) return assetResponse("text/css", "app.css");
                if ("/app.js".equals(path)) return assetResponse("text/javascript", "app.js");
                if ("/".equals(path) || "/index.html".equals(path)) return assetResponse("text/html", "index.html");
                if (path.startsWith("/photos/")) {
                    String name = path.substring("/photos/".length());
                    boolean thumb = name.endsWith(".thumb.jpg");
                    String sha = name.replace(".thumb.jpg", "").replace(".jpg", "");
                    byte[] bytes = Core.nativeThumb(sha, thumb ? 1 : 0);
                    if (bytes == null) return empty("image/jpeg");
                    return new WebResourceResponse("image/jpeg", null, 200, "OK", headers(), new ByteArrayInputStream(bytes));
                }
            } catch (Exception err) {
                Log.e(TAG, "intercept " + path, err);
            }
            return empty("text/plain");
        }
    }

    private final class Bridge {
        @JavascriptInterface
        public String postMessage(String json) {
            return Core.nativeCall(json);
        }

        @JavascriptInterface
        public void takePhoto() {
            runOnUiThread(MainActivity.this::ensureCamera);
        }

        @JavascriptInterface
        public void shareLog() {
            runOnUiThread(MainActivity.this::shareLog);
        }

        @JavascriptInterface
        public void log(String line) {
            note(line);
        }
    }

    private File diagFile() {
        return new File(getFilesDir(), "diagnostics.log");
    }

    private void note(String msg) {
        Log.i(TAG, msg);
        synchronized (this) {
            try {
                File file = diagFile();
                if (file.length() > 200_000) {
                    String tail = tail(file, 400);
                    writeSmall(file, tail);
                }
                try (FileOutputStream out = new FileOutputStream(file, true)) {
                    out.write((msg + "\n").getBytes(StandardCharsets.UTF_8));
                }
            } catch (Exception err) {
                Log.e(TAG, "diag", err);
            }
        }
    }

    private WebResourceResponse assetResponse(String mime, String name) throws Exception {
        return new WebResourceResponse(mime, "utf-8", 200, "OK", headers(), new ByteArrayInputStream(readAssetBytes(name)));
    }

    private static WebResourceResponse empty(String mime) {
        return new WebResourceResponse(mime, "utf-8", 403, "blocked", headers(), new ByteArrayInputStream(new byte[0]));
    }

    private static Map<String, String> headers() {
        Map<String, String> headers = new HashMap<>();
        headers.put("Cache-Control", "no-store");
        return headers;
    }

    private void copyAssetIfNeeded(String name, File dest) {
        if (dest.isFile() && dest.length() > 1000) return;
        try (InputStream in = getAssets().open(name); FileOutputStream out = new FileOutputStream(dest)) {
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) >= 0) out.write(buf, 0, n);
        } catch (Exception err) {
            note("copy " + name + " " + err);
        }
    }

    private String readAsset(String name) {
        try {
            return new String(readAssetBytes(name), StandardCharsets.UTF_8);
        } catch (Exception err) {
            return "<p>Missing " + name + "</p>";
        }
    }

    private byte[] readAssetBytes(String name) throws Exception {
        try (InputStream in = getAssets().open(name)) {
            return readStream(in);
        }
    }

    private static byte[] readStream(InputStream in) throws Exception {
        java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
        byte[] buf = new byte[8192];
        int n;
        while ((n = in.read(buf)) >= 0) out.write(buf, 0, n);
        return out.toByteArray();
    }

    private static String readSmall(File file) throws Exception {
        try (InputStream in = new java.io.FileInputStream(file)) {
            return new String(readStream(in), StandardCharsets.UTF_8);
        }
    }

    private static void writeSmall(File file, String text) throws Exception {
        File parent = file.getParentFile();
        if (parent != null && !parent.isDirectory()) parent.mkdirs();
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(text.getBytes(StandardCharsets.UTF_8));
        }
    }

    private static String tail(File file, int lines) {
        if (!file.isFile()) return "";
        try {
            String text = readSmall(file);
            String[] parts = text.split("\n");
            int start = Math.max(0, parts.length - lines);
            StringBuilder out = new StringBuilder();
            for (int i = start; i < parts.length; i++) out.append(parts[i]).append('\n');
            return out.toString();
        } catch (Exception err) {
            return "could not read log: " + err + "\n";
        }
    }
}
