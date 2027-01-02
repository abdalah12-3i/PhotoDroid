package IA.photodroid;

import android.content.Context;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;

/** Optional, explicitly downloaded Real-ESRGAN x2plus model. The exact model hash is verified. */
final class AiUpscaleModelStore {
    private static final String MODEL_URL =
            "https://huggingface.co/swyrocks/unfade-realesrgan-x2plus-onnx/resolve/main/realesrgan-x2plus.onnx";
    private static final String MODEL_SHA256 =
            "4f17d96ebe9ece84257464c574d93a3cc3e7604da2097815e02952a1c84c1cb9";
    private static final long MIN_BYTES = 60L * 1024L * 1024L;
    private static final long MAX_BYTES = 90L * 1024L * 1024L;

    private AiUpscaleModelStore() {}

    static File modelFile(Context context) {
        return new File(new File(context.getFilesDir(), "ai-models"), "realesrgan-x2plus.onnx");
    }

    static synchronized boolean isInstalled(Context context) {
        File model = modelFile(context);
        if (!model.isFile() || model.length() < MIN_BYTES || model.length() > MAX_BYTES) return false;
        try {
            return MODEL_SHA256.equals(sha256(model));
        } catch (Exception ignored) {
            return false;
        }
    }

    static synchronized void remove(Context context) throws Exception {
        File model = modelFile(context);
        File partial = new File(model.getAbsolutePath() + ".part");
        if (partial.exists() && !partial.delete()) throw new Exception("Could not remove the partial upscaler download");
        if (model.exists() && !model.delete()) throw new Exception("Could not remove the upscaler model");
    }

    static synchronized void install(Context context) throws Exception {
        if (isInstalled(context)) return;
        File model = modelFile(context);
        File parent = model.getParentFile();
        if (parent == null || (!parent.isDirectory() && !parent.mkdirs())) {
            throw new Exception("Could not create the private AI model folder");
        }
        File partial = new File(model.getAbsolutePath() + ".part");
        if (partial.exists() && !partial.delete()) throw new Exception("Could not reset the partial model download");
        HttpURLConnection connection = null;
        try {
            connection = (HttpURLConnection) new URL(MODEL_URL).openConnection();
            connection.setConnectTimeout(15_000);
            connection.setReadTimeout(45_000);
            connection.setInstanceFollowRedirects(true);
            connection.setRequestProperty("User-Agent", "PhotoDroid/AI-upscaler");
            int status = connection.getResponseCode();
            if (status != HttpURLConnection.HTTP_OK) throw new Exception("Model download returned HTTP " + status);
            long announced = connection.getContentLengthLong();
            if (announced > MAX_BYTES) throw new Exception("The upscaler model is larger than the allowed 90 MiB");
            try (InputStream input = connection.getInputStream();
                 FileOutputStream output = new FileOutputStream(partial, false)) {
                byte[] buffer = new byte[1 << 16];
                long total = 0;
                int read;
                while ((read = input.read(buffer)) != -1) {
                    total += read;
                    if (total > MAX_BYTES) throw new Exception("The upscaler model exceeded the 90 MiB limit");
                    output.write(buffer, 0, read);
                }
                output.flush();
                output.getFD().sync();
            }
            if (partial.length() < MIN_BYTES || partial.length() > MAX_BYTES) {
                throw new Exception("The downloaded upscaler model has an unexpected size");
            }
            if (!MODEL_SHA256.equals(sha256(partial))) throw new Exception("The upscaler model SHA-256 did not match");
            if (model.exists() && !model.delete()) throw new Exception("Could not replace the previous upscaler model");
            if (!partial.renameTo(model)) throw new Exception("Could not finalize the upscaler model");
        } catch (Exception error) {
            if (partial.exists()) partial.delete();
            throw error;
        } finally {
            if (connection != null) connection.disconnect();
        }
    }

    private static String sha256(File file) throws Exception {
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        try (InputStream input = new FileInputStream(file)) {
            byte[] buffer = new byte[1 << 16];
            int read;
            while ((read = input.read(buffer)) != -1) digest.update(buffer, 0, read);
        }
        StringBuilder out = new StringBuilder(64);
        for (byte value : digest.digest()) out.append(String.format(java.util.Locale.ROOT, "%02x", value & 0xff));
        return out.toString();
    }
}
