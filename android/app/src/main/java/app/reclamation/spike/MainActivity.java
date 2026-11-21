package app.reclamation.spike;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Bundle;
import android.provider.MediaStore;
import android.util.Base64;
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
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

/**
 * Tiny Android shell. The system WebView draws ui/ and calls the Rust core
 * through {@link Core}. No app framework.
 */
public class MainActivity extends Activity {
    static final String TAG = "ReclamationSpike";
    private static final int REQ_CAMERA = 1001;
    private static final int REQ_PERM = 42;

    private WebView webView;
    private String phase = "";
    private String projectEid;
    private File captureFile;
    private boolean cameraStarted;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        if (getIntent() != null && getIntent().getStringExtra("phase") != null) {
            phase = getIntent().getStringExtra("phase");
        }
        File dir = getFilesDir();
        File map = new File(dir, "map.mbtiles");
        copyAssetIfNeeded("map.mbtiles", map);
        String opened = Core.nativeOpen(dir.getAbsolutePath(), "android-phone", map.getAbsolutePath());
        Log.i(TAG, "SPIKE_NATIVE_OPEN " + opened);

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
        String html = readAsset("index.html");
        webView.loadDataWithBaseURL("https://spike.local/", html, "text/html", "utf-8", null);

        if ("camera".equals(phase)) {
            webView.post(this::ensureCamera);
        }
    }

    private void ensureCamera() {
        if (cameraStarted) return;
        cameraStarted = true;
        try {
            JSONObject created = new JSONObject(Core.nativeCall(
                    "{\"id\":2,\"method\":\"create\",\"params\":{\"entity\":\"project\",\"fields\":{\"name\":\"Camera photo\",\"phase\":\"Planning\",\"site\":\"Site 1\"}}}"));
            projectEid = created.getJSONObject("result").getString("eid");
            Log.i(TAG, "SPIKE_CAMERA_PROJECT " + projectEid);
        } catch (Exception err) {
            Log.e(TAG, "SPIKE_CAMERA_PROJECT_FAIL " + err);
            return;
        }
        if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{Manifest.permission.CAMERA}, REQ_PERM);
        } else {
            launchCamera();
        }
    }

    private void launchCamera() {
        try {
            captureFile = new File(getCacheDir(), "capture.jpg");
            if (captureFile.exists() && !captureFile.delete()) {
                Log.w(TAG, "could not replace previous capture");
            }
            Uri uri = FileProvider.getUriForFile(this, getPackageName() + ".fileprovider", captureFile);
            Intent intent = new Intent(MediaStore.ACTION_IMAGE_CAPTURE);
            intent.putExtra(MediaStore.EXTRA_OUTPUT, uri);
            intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_READ_URI_PERMISSION);
            intent.setClipData(android.content.ClipData.newRawUri("photo", uri));
            startActivityForResult(intent, REQ_CAMERA);
            Log.i(TAG, "SPIKE_CAMERA_INTENT");
        } catch (Exception err) {
            Log.e(TAG, "SPIKE_CAMERA_MISSING " + err);
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(requestCode, permissions, results);
        if (requestCode == REQ_PERM && results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED) {
            launchCamera();
        } else if (requestCode == REQ_PERM) {
            Log.e(TAG, "SPIKE_CAMERA_DENIED");
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQ_CAMERA) return;
        if (resultCode != RESULT_OK || captureFile == null || !captureFile.isFile()) {
            Log.e(TAG, "SPIKE_CAMERA_CANCEL result=" + resultCode);
            return;
        }
        try {
            byte[] jpeg = readFile(captureFile);
            // Some camera apps return a bitmap extra and an empty EXTRA_OUTPUT.
            if (jpeg.length < 32 && data != null && data.getExtras() != null) {
                Object extra = data.getExtras().get("data");
                if (extra instanceof Bitmap bitmap) {
                    java.io.ByteArrayOutputStream bos = new java.io.ByteArrayOutputStream();
                    bitmap.compress(Bitmap.CompressFormat.JPEG, 90, bos);
                    jpeg = bos.toByteArray();
                }
            }
            String b64 = Base64.encodeToString(jpeg, Base64.NO_WRAP);
            String json = "{\"id\":3,\"method\":\"save_photo\",\"params\":{\"project_eid\":"
                    + JSONObject.quote(projectEid)
                    + ",\"caption\":\"Camera\",\"jpeg_b64\":\"" + b64 + "\"}}";
            String saved = Core.nativeCall(json);
            Log.i(TAG, "SPIKE_CAMERA_SAVED " + saved);
            try (FileOutputStream out = new FileOutputStream(new File(getFilesDir(), "camera-result.json"))) {
                out.write(saved.getBytes(StandardCharsets.UTF_8));
            }
        } catch (Exception err) {
            Log.e(TAG, "SPIKE_CAMERA_SAVE_FAIL " + err);
        }
    }

    private final class LocalClient extends WebViewClient {
        @Override
        public void onPageFinished(WebView view, String url) {
            String js = "window.SPIKE_THUMB_BASE=" + JSONObject.quote("https://spike.local/photos/") + ";";
            if (phase != null && !phase.isEmpty() && !"camera".equals(phase)) {
                js += "runAuto(" + JSONObject.quote(phase) + ");";
            }
            view.evaluateJavascript(js, null);
            Log.i(TAG, "SPIKE_PAGE " + phase);
        }

        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            Uri uri = request.getUrl();
            if (uri == null || "data".equals(uri.getScheme())) {
                return null;
            }
            if (!"spike.local".equals(uri.getHost())) {
                Log.w(TAG, "SPIKE_BLOCKED " + uri);
                return empty("text/plain");
            }
            Log.i(TAG, "SPIKE_LOCAL " + uri.getPath());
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
        public void log(String line) {
            Log.i(TAG, line);
        }
    }

    private WebResourceResponse assetResponse(String mime, String name) throws Exception {
        byte[] bytes = readAssetBytes(name);
        return new WebResourceResponse(mime, "utf-8", 200, "OK", headers(), new ByteArrayInputStream(bytes));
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
            Log.e(TAG, "copy " + name, err);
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

    private static byte[] readFile(File file) throws Exception {
        try (InputStream in = new java.io.FileInputStream(file)) {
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
}
