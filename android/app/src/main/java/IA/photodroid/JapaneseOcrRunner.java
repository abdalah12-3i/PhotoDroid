package IA.photodroid;

import android.content.Context;
import android.graphics.Rect;
import android.net.Uri;

import com.google.mlkit.vision.common.InputImage;
import com.google.mlkit.vision.text.Text;
import com.google.mlkit.vision.text.TextRecognition;
import com.google.mlkit.vision.text.TextRecognizer;
import com.google.mlkit.vision.text.japanese.JapaneseTextRecognizerOptions;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/** On-device Japanese OCR. The bundled ML Kit model runs locally; no image is uploaded. */
final class JapaneseOcrRunner {
    interface Callback {
        void complete(File result, Exception error);
    }

    private JapaneseOcrRunner() {}

    static void recognize(Context context, File input, File output, Callback callback) {
        final android.graphics.BitmapFactory.Options dimensions =
                new android.graphics.BitmapFactory.Options();
        dimensions.inJustDecodeBounds = true;
        android.graphics.BitmapFactory.decodeFile(input.getAbsolutePath(), dimensions);
        final int width = dimensions.outWidth;
        final int height = dimensions.outHeight;
        if (width <= 0 || height <= 0 || (long) width * height > 20_000_000L) {
            callback.complete(null, new IllegalArgumentException(
                    "OCR image is invalid or exceeds 20 megapixels"));
            return;
        }

        final TextRecognizer recognizer = TextRecognition.getClient(
                new JapaneseTextRecognizerOptions.Builder().build());
        try {
            InputImage image = InputImage.fromFilePath(context, Uri.fromFile(input));
            recognizer.process(image)
                    .addOnSuccessListener(result -> {
                        try {
                            JSONObject root = new JSONObject();
                            root.put("version", 1);
                            root.put("width", width);
                            root.put("height", height);
                            JSONArray blocks = new JSONArray();
                            for (Text.TextBlock block : result.getTextBlocks()) {
                                Rect box = block.getBoundingBox();
                                if (box == null || block.getText() == null
                                        || block.getText().trim().isEmpty()) continue;
                                JSONObject item = new JSONObject();
                                item.put("text", block.getText());
                                item.put("x", Math.max(0, box.left));
                                item.put("y", Math.max(0, box.top));
                                item.put("right", Math.min(width, box.right));
                                item.put("bottom", Math.min(height, box.bottom));
                                blocks.put(item);
                            }
                            root.put("blocks", blocks);
                            File parent = output.getParentFile();
                            if (parent == null || (!parent.isDirectory() && !parent.mkdirs())) {
                                throw new java.io.IOException("Could not create OCR result folder");
                            }
                            File partial = new File(output.getAbsolutePath() + ".part");
                            try (FileOutputStream stream = new FileOutputStream(partial, false)) {
                                stream.write(root.toString().getBytes(StandardCharsets.UTF_8));
                                stream.flush();
                                stream.getFD().sync();
                            }
                            if (output.exists() && !output.delete()) {
                                partial.delete();
                                throw new java.io.IOException("Could not replace the previous OCR result");
                            }
                            if (!partial.renameTo(output)) {
                                partial.delete();
                                throw new java.io.IOException("Could not finalize the OCR result");
                            }
                            callback.complete(output, null);
                        } catch (Exception error) {
                            callback.complete(null, error);
                        }
                    })
                    .addOnFailureListener(error -> callback.complete(null, error))
                    .addOnCompleteListener(task -> recognizer.close());
        } catch (Exception error) {
            recognizer.close();
            callback.complete(null, error);
        }
    }
}
