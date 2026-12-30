package org.openbulanci.game;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.ActivityNotFoundException;
import android.content.DialogInterface;
import android.content.Intent;
import android.os.ParcelFileDescriptor;
import android.os.Build;
import android.text.InputType;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.Toast;
import java.io.IOException;
import java.util.concurrent.CompletableFuture;

public final class BulanciActivity extends NativeActivity {
    private static final int OPEN_DOCUMENT = 1;
    private static final int SAVE_DOCUMENT = 2;
    private CompletableFuture<ParcelFileDescriptor> pendingFile;

    public CompletableFuture<ParcelFileDescriptor> chooseDocument(String suggestedName) {
        CompletableFuture<ParcelFileDescriptor> result = new CompletableFuture<>();
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed() || pendingFile != null) {
                result.complete(null);
                return;
            }
            boolean save = !suggestedName.isEmpty();
            Intent intent = new Intent(save ? Intent.ACTION_CREATE_DOCUMENT : Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType(save ? "application/octet-stream" : "*/*");
            if (save) intent.putExtra(Intent.EXTRA_TITLE, suggestedName);
            pendingFile = result;
            try {
                startActivityForResult(intent, save ? SAVE_DOCUMENT : OPEN_DOCUMENT);
            } catch (ActivityNotFoundException | SecurityException error) {
                pendingFile = null;
                fileError(result);
            }
        });
        return result;
    }

    private void fileError(CompletableFuture<ParcelFileDescriptor> result) {
        result.complete(null);
        runOnUiThread(() -> Toast.makeText(this, "Soubor se nepodařilo otevřít.", Toast.LENGTH_LONG).show());
    }

    @Override
    protected void onActivityResult(int request, int status, Intent data) {
        super.onActivityResult(request, status, data);
        if (request != OPEN_DOCUMENT && request != SAVE_DOCUMENT) return;
        CompletableFuture<ParcelFileDescriptor> result = pendingFile;
        pendingFile = null;
        if (result == null) return;
        if (status != RESULT_OK || data == null || data.getData() == null) {
            result.complete(null);
            return;
        }
        CompletableFuture.runAsync(() -> {
            try {
                ParcelFileDescriptor file = getContentResolver().openFileDescriptor(
                        data.getData(), request == SAVE_DOCUMENT ? "wt" : "r");
                if (file == null) {
                    fileError(result);
                } else if (!result.complete(file)) {
                    file.close();
                }
            } catch (IOException | SecurityException | IllegalArgumentException error) {
                fileError(result);
            }
        });
    }

    @Override
    protected void onDestroy() {
        if (pendingFile != null) pendingFile.cancel(false);
        super.onDestroy();
    }

    public void fullscreen(boolean enabled) {
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed()) return;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                WindowInsetsController bars = getWindow().getInsetsController();
                if (bars == null) return;
                if (enabled) {
                    bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                    bars.hide(WindowInsets.Type.navigationBars());
                } else {
                    bars.show(WindowInsets.Type.navigationBars());
                }
            } else {
                int flags = enabled ? View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        : View.SYSTEM_UI_FLAG_VISIBLE;
                getWindow().getDecorView().setSystemUiVisibility(flags);
            }
        });
    }

    public CompletableFuture<String> editText(String mode, String value) {
        CompletableFuture<String> result = new CompletableFuture<>();
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed() || result.isCancelled()) {
                result.complete(null);
                return;
            }
            boolean chat = mode.equals("chat");
            EditText field = new EditText(this);
            field.setSingleLine(true);
            field.setInputType(inputType(mode));
            field.setImeOptions(EditorInfo.IME_FLAG_NO_EXTRACT_UI |
                    (chat ? EditorInfo.IME_ACTION_SEND : EditorInfo.IME_ACTION_DONE));
            field.setText(value);
            field.selectAll();

            AlertDialog dialog = new AlertDialog.Builder(this)
                    .setView(field)
                    .setPositiveButton(android.R.string.ok, (box, id) -> result.complete(field.getText().toString()))
                    .setNegativeButton(android.R.string.cancel, null)
                    .create();
            dialog.setOnDismissListener(box -> result.complete(null));
            field.setOnEditorActionListener((view, action, key) -> {
                if (action == EditorInfo.IME_ACTION_DONE || action == EditorInfo.IME_ACTION_SEND ||
                        (key != null && key.getAction() == KeyEvent.ACTION_DOWN && key.getKeyCode() == KeyEvent.KEYCODE_ENTER)) {
                    dialog.getButton(DialogInterface.BUTTON_POSITIVE).performClick();
                    return true;
                }
                return false;
            });
            dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE |
                    WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
            field.requestFocus();
            dialog.show();
            result.whenComplete((text, error) -> runOnUiThread(dialog::dismiss));
        });
        return result;
    }

    private static int inputType(String mode) {
        switch (mode) {
            case "numeric": return InputType.TYPE_CLASS_NUMBER;
            case "url": return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI;
            case "chat": return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_SHORT_MESSAGE;
            default: return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        }
    }
}
