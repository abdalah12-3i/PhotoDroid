package IA.photodroid;

import android.graphics.Bitmap;

import ai.onnxruntime.OnnxTensor;
import ai.onnxruntime.OrtEnvironment;
import ai.onnxruntime.OrtSession;
import ai.onnxruntime.OnnxValue;

import java.lang.reflect.Array;
import java.nio.FloatBuffer;
import java.util.Map;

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

        FloatBuffer input = FloatBuffer.allocate(3 * PIXELS);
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
                if (values.length < PIXELS) {
                    throw new IllegalStateException("Unexpected segmentation output size: " + values.length);
                }
                byte[] mask = new byte[PIXELS];
                float min = Float.POSITIVE_INFINITY;
                float max = Float.NEGATIVE_INFINITY;
                for (int i = 0; i < PIXELS; i++) {
                    min = Math.min(min, values[i]);
                    max = Math.max(max, values[i]);
                }
                // U2-Net saliency outputs may be logits or probabilities depending on export.
                boolean logits = min < 0.0f || max > 1.0f;
                for (int i = 0; i < PIXELS; i++) {
                    float value = values[i];
                    if (!Float.isFinite(value)) value = 0.0f;
                    if (logits) value = (float) (1.0 / (1.0 + Math.exp(-value)));
                    value = Math.max(0.0f, Math.min(1.0f, value));
                    mask[i] = (byte) Math.round(value * 255.0f);
                }
                return mask;
            }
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
