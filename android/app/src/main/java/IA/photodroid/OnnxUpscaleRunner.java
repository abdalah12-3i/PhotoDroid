package IA.photodroid;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;

import ai.onnxruntime.OnnxTensor;
import ai.onnxruntime.OrtEnvironment;
import ai.onnxruntime.OrtSession;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.FloatBuffer;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** Tiled CPU Real-ESRGAN x2 inference with bounded working memory. */
final class OnnxUpscaleRunner {
    private static final int TILE = 64;
    private static final int STEP = 56;
    private static final long MAX_INPUT_PIXELS = 2_000_000L;

    private OnnxUpscaleRunner() {}

    static void upscaleToFile(String modelPath, File inputFile, File outputFile) throws Exception {
        BitmapFactory.Options bounds = new BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        BitmapFactory.decodeFile(inputFile.getAbsolutePath(), bounds);
        int width = bounds.outWidth;
        int height = bounds.outHeight;
        if (width < 32 || height < 32 || (long) width * height > MAX_INPUT_PIXELS) {
            throw new IllegalArgumentException("AI 2× upscale supports images from 32 px up to 2 megapixels on this device");
        }
        Bitmap source = BitmapFactory.decodeFile(inputFile.getAbsolutePath());
        if (source == null) throw new IllegalArgumentException("Could not decode the AI upscale input");
        Bitmap output = null;
        File partial = new File(outputFile.getAbsolutePath() + ".part");
        try {
            int outputWidth = Math.multiplyExact(width, 2);
            int outputHeight = Math.multiplyExact(height, 2);
            output = Bitmap.createBitmap(outputWidth, outputHeight, Bitmap.Config.ARGB_8888);
            int[] xStarts = tileStarts(width);
            int[] yStarts = tileStarts(height);

            OrtEnvironment environment = OrtEnvironment.getEnvironment();
            try (OrtSession.SessionOptions options = new OrtSession.SessionOptions()) {
                options.setIntraOpNumThreads(2);
                options.setInterOpNumThreads(1);
                try (OrtSession session = environment.createSession(modelPath, options)) {
                    if (!session.getInputNames().contains("input") || !session.getOutputNames().contains("output")) {
                        throw new IllegalStateException("Unexpected Real-ESRGAN ONNX input/output names");
                    }
                    float[] inputValues = new float[3 * TILE * TILE];
                    int[] outputRow = new int[outputWidth];
                    for (int yi = 0; yi < yStarts.length; yi++) {
                        int startY = yStarts[yi];
                        int writeY0 = yi == 0 ? 0 : midpoint(yStarts[yi - 1] + TILE, startY);
                        int writeY1 = yi == yStarts.length - 1 ? height : midpoint(startY + TILE, yStarts[yi + 1]);
                        for (int xi = 0; xi < xStarts.length; xi++) {
                            int startX = xStarts[xi];
                            int writeX0 = xi == 0 ? 0 : midpoint(xStarts[xi - 1] + TILE, startX);
                            int writeX1 = xi == xStarts.length - 1 ? width : midpoint(startX + TILE, xStarts[xi + 1]);
                            fillInput(source, startX, startY, inputValues);
                            FloatBuffer tensorData = ByteBuffer.allocateDirect(inputValues.length * Float.BYTES)
                                    .order(ByteOrder.nativeOrder()).asFloatBuffer();
                            tensorData.put(inputValues).rewind();
                            try (OnnxTensor tensor = OnnxTensor.createTensor(
                                         environment, tensorData, new long[]{1, 3, TILE, TILE});
                                 OrtSession.Result result = session.run(Collections.singletonMap("input", tensor))) {
                                if (result.size() == 0 || result.get("output").isEmpty()) {
                                    throw new IllegalStateException("Real-ESRGAN returned no output");
                                }
                                Object raw = result.get("output").get().getValue();
                                if (!(raw instanceof float[][][][])) {
                                    throw new IllegalStateException("Real-ESRGAN returned an unsupported tensor type");
                                }
                                float[][][][] values = (float[][][][]) raw;
                                if (values.length != 1 || values[0].length != 3
                                        || values[0][0].length != TILE * 2
                                        || values[0][0][0].length != TILE * 2) {
                                    throw new IllegalStateException("Real-ESRGAN returned an unexpected tensor shape");
                                }
                                int tileX0 = (writeX0 - startX) * 2;
                                int tileX1 = (writeX1 - startX) * 2;
                                int tileY0 = (writeY0 - startY) * 2;
                                int tileY1 = (writeY1 - startY) * 2;
                                int rowWidth = (writeX1 - writeX0) * 2;
                                for (int localY = tileY0; localY < tileY1; localY++) {
                                    for (int localX = tileX0; localX < tileX1; localX++) {
                                        int r = toByte(values[0][0][localY][localX]);
                                        int g = toByte(values[0][1][localY][localX]);
                                        int b = toByte(values[0][2][localY][localX]);
                                        outputRow[localX - tileX0] = 0xff000000 | (r << 16) | (g << 8) | b;
                                    }
                                    output.setPixels(outputRow, 0, rowWidth,
                                            writeX0 * 2, writeY0 * 2 + (localY - tileY0), rowWidth, 1);
                                }
                            }
                        }
                    }
                }
            }

            File parent = outputFile.getParentFile();
            if (parent == null || (!parent.isDirectory() && !parent.mkdirs())) {
                throw new java.io.IOException("Could not create AI upscale output folder");
            }
            try (FileOutputStream stream = new FileOutputStream(partial, false)) {
                if (!output.compress(Bitmap.CompressFormat.PNG, 100, stream)) {
                    throw new java.io.IOException("Could not encode the upscaled PNG");
                }
                stream.flush();
                stream.getFD().sync();
            }
            if (outputFile.exists() && !outputFile.delete()) {
                throw new java.io.IOException("Could not replace the previous upscale result");
            }
            if (!partial.renameTo(outputFile)) {
                throw new java.io.IOException("Could not finalize the upscale result");
            }
        } finally {
            if (output != null && !output.isRecycled()) output.recycle();
            if (source != null && !source.isRecycled()) source.recycle();
            if (partial.exists()) partial.delete();
        }
    }

    private static int[] tileStarts(int dimension) {
        List<Integer> starts = new ArrayList<>();
        if (dimension <= TILE) {
            starts.add(0);
        } else {
            int last = dimension - TILE;
            for (int at = 0; ; at += STEP) {
                int start = Math.min(at, last);
                if (starts.isEmpty() || starts.get(starts.size() - 1) != start) starts.add(start);
                if (start == last) break;
            }
        }
        int[] result = new int[starts.size()];
        for (int i = 0; i < starts.size(); i++) result[i] = starts.get(i);
        return result;
    }

    private static int midpoint(int a, int b) {
        return (a + b) / 2;
    }

    private static void fillInput(Bitmap source, int startX, int startY, float[] values) {
        int width = source.getWidth();
        int height = source.getHeight();
        int plane = TILE * TILE;
        for (int y = 0; y < TILE; y++) {
            int sy = Math.min(height - 1, startY + y);
            for (int x = 0; x < TILE; x++) {
                int sx = Math.min(width - 1, startX + x);
                int color = source.getPixel(sx, sy);
                int alpha = (color >>> 24) & 0xff;
                float r = (((color >>> 16) & 0xff) * alpha + 255.0f * (255 - alpha)) / (255.0f * 255.0f);
                float g = (((color >>> 8) & 0xff) * alpha + 255.0f * (255 - alpha)) / (255.0f * 255.0f);
                float b = ((color & 0xff) * alpha + 255.0f * (255 - alpha)) / (255.0f * 255.0f);
                int index = y * TILE + x;
                values[index] = r;
                values[plane + index] = g;
                values[2 * plane + index] = b;
            }
        }
    }

    private static int toByte(float value) {
        if (!Float.isFinite(value)) return 255;
        return Math.max(0, Math.min(255, Math.round(value * 255.0f)));
    }
}
