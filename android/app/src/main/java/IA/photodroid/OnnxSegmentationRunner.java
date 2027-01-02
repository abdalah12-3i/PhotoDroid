package IA.photodroid;

import android.graphics.Bitmap;

import ai.onnxruntime.OnnxTensor;
import ai.onnxruntime.OrtEnvironment;
import ai.onnxruntime.OrtSession;
import ai.onnxruntime.OnnxValue;

import java.lang.reflect.Array;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.FloatBuffer;

/**
 * One-shot U2-Netp CPU inference. Sessions are deliberately closed after each task to keep
 * resident memory bounded on low-RAM phones. The caller owns the returned alpha mask.
 */
final class OnnxSegmentationRunner {
    private static final int EDGE = 320;
    private static final int PIXELS = EDGE * EDGE;
    private static final float[] MEAN = {0.485f, 0.456f, 0.406f};
    private static final float[] STD = {0.229f, 0.224f, 0.225f};

    private OnnxSegmentationRunner() {}

    static byte[] createForegroundMask(String modelPath, Bitmap source) throws Exception {
        if (source == null || source.isRecycled() || source.getWidth() <= 0 || source.getHeight() <= 0) {
            throw new IllegalArgumentException("A valid source image is required");
        }
        Bitmap scaled = Bitmap.createScaledBitmap(source, EDGE, EDGE, true);
        int[] pixels = new int[PIXELS];
        scaled.getPixels(pixels, 0, EDGE, 0, 0, EDGE, EDGE);
        if (scaled != source) scaled.recycle();

        FloatBuffer input = ByteBuffer.allocateDirect(3 * PIXELS * Float.BYTES)
                .order(ByteOrder.nativeOrder()).asFloatBuffer();
        for (int channel = 0; channel < 3; channel++) {
            for (int i = 0; i < PIXELS; i++) {
                int color = pixels[i];
                int component = channel == 0 ? ((color >>> 16) & 0xff)
                        : channel == 1 ? ((color >>> 8) & 0xff) : (color & 0xff);
                float normalized = (component / 255.0f - MEAN[channel]) / STD[channel];
                input.put(channel * PIXELS + i, normalized);
            }
        }

        OrtEnvironment environment = OrtEnvironment.getEnvironment();
        try (OrtSession.SessionOptions options = new OrtSession.SessionOptions()) {
            options.setIntraOpNumThreads(2);
            options.setInterOpNumThreads(1);
            try (OrtSession session = environment.createSession(modelPath, options);
                 OnnxTensor tensor = OnnxTensor.createTensor(
                         environment, input, new long[]{1, 3, EDGE, EDGE});
                 OrtSession.Result result = session.run(
                         java.util.Collections.singletonMap(
                                 session.getInputNames().iterator().next(), tensor))) {
                if (result.size() == 0) throw new IllegalStateException("The segmentation model returned no output");
                OnnxValue output = result.get(0);
                if (output == null) throw new IllegalStateException("The segmentation model returned an empty output");
                float[] values = flatten(output.getValue());
                if (values.length != PIXELS) {
                    throw new IllegalStateException("Unexpected segmentation output size: " + values.length
                            + " (expected " + PIXELS + ")");
                }
                byte[] mask = new byte[PIXELS];
                float min = Float.POSITIVE_INFINITY;
                float max = Float.NEGATIVE_INFINITY;
                for (int i = 0; i < PIXELS; i++) {
                    if (!Float.isFinite(values[i])) continue;
                    min = Math.min(min, values[i]);
                    max = Math.max(max, values[i]);
                }
                if (!Float.isFinite(min) || !Float.isFinite(max)) {
                    throw new IllegalStateException("The segmentation model returned no finite saliency values");
                }
                // The pinned U2-Netp model card specifies min-max normalization of the fused
                // saliency output before it is expanded to the source image's alpha channel.
                float range = max - min;
                for (int i = 0; i < PIXELS; i++) {
                    float value = Float.isFinite(values[i]) ? values[i] : min;
                    value = range > 1.0e-8f ? (value - min) / range : 0.0f;
                    value = Math.max(0.0f, Math.min(1.0f, value));
                    mask[i] = (byte) Math.round(value * 255.0f);
                }
                return mask;
            }
        }
    }


    /**
     * Runs saliency inference and writes a full-resolution transparent foreground PNG.
     * The source image is never modified. The mask is resampled to the original dimensions,
     * so consumers can align it with the document without guessing the model's 320px grid.
     */
    static void segmentToFile(String modelPath, java.io.File inputFile, java.io.File outputFile) throws Exception {
        android.graphics.BitmapFactory.Options bounds = new android.graphics.BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        android.graphics.BitmapFactory.decodeFile(inputFile.getAbsolutePath(), bounds);
        int width = bounds.outWidth;
        int height = bounds.outHeight;
        if (width <= 0 || height <= 0 || (long) width * height > 12_000_000L) {
            throw new IllegalArgumentException("Image is too large for on-device AI segmentation (maximum 12 megapixels)");
        }
        android.graphics.Bitmap source = android.graphics.BitmapFactory.decodeFile(inputFile.getAbsolutePath());
        if (source == null) throw new IllegalArgumentException("Could not decode the AI input image");
        android.graphics.Bitmap foreground = null;
        java.io.File partial = new java.io.File(outputFile.getAbsolutePath() + ".part");
        try {
            byte[] lowResolution = createForegroundMask(modelPath, source);
            // Apply the soft saliency mask row-by-row. Interpolate directly from the 320px
            // model output instead of allocating a second full-resolution mask bitmap; on a
            // 12MP image that saves roughly another 48 MiB of peak heap.
            foreground = android.graphics.Bitmap.createBitmap(
                    width, height, android.graphics.Bitmap.Config.ARGB_8888);
            int[] sourceRow = new int[width];
            int[] x0 = new int[width];
            int[] x1 = new int[width];
            float[] xWeight = new float[width];
            for (int x = 0; x < width; x++) {
                float sample = Math.max(0.0f, Math.min(EDGE - 1.0f,
                        ((x + 0.5f) * EDGE / width) - 0.5f));
                x0[x] = (int) sample;
                x1[x] = Math.min(EDGE - 1, x0[x] + 1);
                xWeight[x] = sample - x0[x];
            }
            for (int y = 0; y < height; y++) {
                source.getPixels(sourceRow, 0, width, 0, y, width, 1);
                float sampleY = Math.max(0.0f, Math.min(EDGE - 1.0f,
                        ((y + 0.5f) * EDGE / height) - 0.5f));
                int y0 = (int) sampleY;
                int y1 = Math.min(EDGE - 1, y0 + 1);
                float yWeight = sampleY - y0;
                int row0 = y0 * EDGE;
                int row1 = y1 * EDGE;
                for (int x = 0; x < width; x++) {
                    float top = (lowResolution[row0 + x0[x]] & 0xff) * (1.0f - xWeight[x])
                            + (lowResolution[row0 + x1[x]] & 0xff) * xWeight[x];
                    float bottom = (lowResolution[row1 + x0[x]] & 0xff) * (1.0f - xWeight[x])
                            + (lowResolution[row1 + x1[x]] & 0xff) * xWeight[x];
                    int alpha = Math.round(top * (1.0f - yWeight) + bottom * yWeight);
                    int originalAlpha = (sourceRow[x] >>> 24) & 0xff;
                    alpha = (alpha * originalAlpha + 127) / 255;
                    sourceRow[x] = (alpha << 24) | (sourceRow[x] & 0x00ffffff);
                }
                foreground.setPixels(sourceRow, 0, width, 0, y, width, 1);
            }

            java.io.File parent = outputFile.getParentFile();
            if (parent == null || (!parent.isDirectory() && !parent.mkdirs())) {
                throw new java.io.IOException("Could not create AI output folder");
            }
            try (java.io.FileOutputStream stream = new java.io.FileOutputStream(partial, false)) {
                if (!foreground.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, stream)) {
                    throw new java.io.IOException("Could not encode the AI foreground PNG");
                }
                stream.flush();
                stream.getFD().sync();
            }
            if (outputFile.exists() && !outputFile.delete()) {
                partial.delete();
                throw new java.io.IOException("Could not replace the previous AI mask");
            }
            if (!partial.renameTo(outputFile)) {
                partial.delete();
                throw new java.io.IOException("Could not finalize the AI mask");
            }
        } finally {
            if (foreground != null && !foreground.isRecycled()) foreground.recycle();
            if (partial.exists()) partial.delete();
            source.recycle();
        }
    }

    private static float[] flatten(Object value) {
        if (value == null || !value.getClass().isArray()) {
            throw new IllegalArgumentException("Unsupported segmentation output tensor");
        }
        int count = countFloats(value);
        float[] result = new float[count];
        int[] offset = {0};
        copyFloats(value, result, offset);
        return result;
    }

    private static int countFloats(Object value) {
        if (value instanceof float[]) return ((float[]) value).length;
        if (value == null || !value.getClass().isArray()) return 0;
        int total = 0;
        for (int i = 0; i < Array.getLength(value); i++) total += countFloats(Array.get(value, i));
        return total;
    }

    private static void copyFloats(Object value, float[] destination, int[] offset) {
        if (value instanceof float[]) {
            float[] row = (float[]) value;
            System.arraycopy(row, 0, destination, offset[0], row.length);
            offset[0] += row.length;
            return;
        }
        for (int i = 0; i < Array.getLength(value); i++) {
            copyFloats(Array.get(value, i), destination, offset);
        }
    }
}
