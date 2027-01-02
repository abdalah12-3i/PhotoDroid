package IA.photodroid;

import android.content.Context;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

/**
 * Explicit, app-private installer for the pinned U2NETP model.
 * Nothing is downloaded at startup. Call install() only after an explicit user action.
 */
final class AiModelStore {
    static final String MODEL_ID = "u2netp-background-removal";
    private static final String MODEL_URL =
            "https://huggingface.co/edgetools/u2netp/resolve/main/u2netp.onnx";
    private static final String MODEL_SHA256 =
            "309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8";
    private static final long MODEL_BYTES = 4_574_861L;
    private static final int CONNECT_TIMEOUT_MS = 15_000;
    private static final int READ_TIMEOUT_MS = 30_000;

    private AiModelStore() {}

    static File modelFile(Context context) {
        return new File(new File(context.getFilesDir(), "ai-models"), "u2netp.onnx");
    }

    static boolean isInstalled(Context context) {
        File model = modelFile(context);
        if (!model.isFile() || model.length() != MODEL_BYTES) return false;
        try {
            return MODEL_SHA256.equals(sha256(model));
        } catch (IOException e) {
            return false;
        }
    }

    static synchronized boolean remove(Context context) throws IOException {
        File model = modelFile(context);
        File partial = new File(model.getParentFile(), model.getName() + ".part");
        boolean removed = !model.exists() || model.delete();
        boolean partialRemoved = !partial.exists() || partial.delete();
        if (!removed || !partialRemoved) {
            throw new IOException("Could not remove the stored AI model");
        }
        return true;
    }

    static synchronized File install(Context context) throws IOException {
        File target = modelFile(context);
        File parent = target.getParentFile();
        if (parent == null || (!parent.isDirectory() && !parent.mkdirs())) {
            throw new IOException("Could not create the private AI model folder");
        }
        if (target.isFile() && target.length() == MODEL_BYTES
                && MODEL_SHA256.equals(sha256(target))) {
            return target;
        }

        File partial = new File(parent, target.getName() + ".part");
        HttpURLConnection connection = null;
        try {
            connection = (HttpURLConnection) new URL(MODEL_URL).openConnection();
            connection.setConnectTimeout(CONNECT_TIMEOUT_MS);
            connection.setReadTimeout(READ_TIMEOUT_MS);
            connection.setInstanceFollowRedirects(true);
            connection.setRequestProperty("Accept", "application/octet-stream");
            connection.connect();
            int status = connection.getResponseCode();
            if (status != HttpURLConnection.HTTP_OK) {
                throw new IOException("Model server returned HTTP " + status);
            }
            long announced = connection.getContentLengthLong();
            if (announced > 0 && announced != MODEL_BYTES) {
                throw new IOException("Unexpected model size: " + announced);
            }

            long copied = 0;
            byte[] buffer = new byte[32 * 1024];
            try (InputStream input = connection.getInputStream();
                 FileOutputStream output = new FileOutputStream(partial, false)) {
                int count;
                while ((count = input.read(buffer)) != -1) {
                    copied += count;
                    if (copied > MODEL_BYTES) {
                        throw new IOException("Model download exceeded the pinned size");
                    }
                    output.write(buffer, 0, count);
                }
                output.flush();
                output.getFD().sync();
            }
            if (copied != MODEL_BYTES) {
                throw new IOException("Incomplete model download: " + copied + " bytes");
            }
            if (!MODEL_SHA256.equals(sha256(partial))) {
                throw new IOException("Model SHA-256 verification failed");
            }
            if (target.exists() && !target.delete()) {
                throw new IOException("Could not replace the previous model file");
            }
            if (!partial.renameTo(target)) {
                throw new IOException("Could not finalize the verified model file");
            }
            return target;
        } finally {
            if (connection != null) connection.disconnect();
            if (partial.exists()) partial.delete();
        }
    }

    private static String sha256(File file) throws IOException {
        final MessageDigest digest;
        try {
            digest = MessageDigest.getInstance("SHA-256");
        } catch (NoSuchAlgorithmException impossible) {
            throw new IOException("SHA-256 is unavailable", impossible);
        }
        byte[] buffer = new byte[32 * 1024];
        try (InputStream input = new FileInputStream(file)) {
            int count;
            while ((count = input.read(buffer)) != -1) digest.update(buffer, 0, count);
        }
        StringBuilder hex = new StringBuilder(64);
        for (byte value : digest.digest()) hex.append(String.format(java.util.Locale.ROOT, "%02x", value & 0xff));
        return hex.toString();
    }
}
