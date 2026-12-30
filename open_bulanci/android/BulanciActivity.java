package org.openbulanci.game;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.DialogInterface;
import android.os.Build;
import android.text.InputType;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import java.util.concurrent.CompletableFuture;

public final class BulanciActivity extends NativeActivity {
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
