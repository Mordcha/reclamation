package app.reclamation.spike;

/** Loads the Rust core and exposes the four calls the shell uses. */
public final class Core {
    static {
        System.loadLibrary("reclamation_core");
    }

    private Core() {}

    public static native String nativeOpen(String dir, String deviceId, String mapPath);

    public static native String nativeCall(String json);

    /** which: 0 = original JPEG, 1 = thumbnail. */
    public static native byte[] nativeThumb(String sha, int which);

    public static native byte[] nativeTile(int z, int x, int y);

    /** Read a JPEG from disk, shrink it if needed, and store it by hash. */
    public static native String nativeSavePhotoFile(String path, String projectEid, String caption);
}
