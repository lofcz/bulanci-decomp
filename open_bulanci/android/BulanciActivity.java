package org.openbulanci.game;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.DialogInterface;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import java.util.concurrent.CompletableFuture;

public final class BulanciActivity extends NativeActivity {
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
