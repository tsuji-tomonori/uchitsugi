// Headless exercise of the actual Swing panel and the release CLI process.
import java.awt.*;
import java.awt.event.*;
import java.awt.image.BufferedImage;
import java.io.*;
import javax.imageio.ImageIO;
import javax.swing.*;

public final class ScreenTest {
    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    static void type(Uchitsugi ui, String text) {
        for (char key : text.toCharArray()) {
            KeyEvent event = new KeyEvent(ui.field, KeyEvent.KEY_TYPED, 0, 0, KeyEvent.VK_UNDEFINED, key);
            for (var l : ui.field.getKeyListeners()) l.keyTyped(event);
            check(event.isConsumed(), "printable key");
        }
    }

    static void expect(Uchitsugi ui, String value) {
        check(ui.field.getText().equals(value), "表示 " + ui.field.getText() + " / 期待値 " + value);
    }

    static void layout(Container panel) {
        panel.doLayout();
        for (Component child : panel.getComponents())
            if (child instanceof Container c) layout(c);
    }

    static void draw(Uchitsugi ui, String name) throws IOException {
        ui.panel.setSize(960, 740);
        layout(ui.panel);
        var image = new BufferedImage(960, 740, BufferedImage.TYPE_INT_RGB);
        var g = image.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        ui.panel.printAll(g);
        g.dispose();
        ImageIO.write(image, "png", new File("target/gui/" + name + ".png"));
    }

    private static JButton findButton(Container parent, String label) {
        for (Component child : parent.getComponents()) {
            if (child instanceof JButton b && b.getText().equals(label)) return b;
            if (child instanceof Container inner) {
                JButton result = findButton(inner, label);
                if (result != null) return result;
            }
        }
        return null;
    }

    private static void click(Uchitsugi ui, String label) {
        JButton button = findButton(ui.panel, label);
        check(button != null && button.isEnabled(), label);
        button.doClick(0);
    }

    static void exercise(Uchitsugi ui) throws IOException {
        type(ui, "lamb");
        expect(ui, "lamb");
        type(ui, "dade");
        expect(ui, "AWS Lambdaで");
        ui.key("Backspace");
        check(ui.state.raw().equals("lambdad"), "K02");
        type(ui, "e");
        expect(ui, "AWS Lambdaで");
        long before = ui.state.revision();
        ui.choose(before, 0, 2);
        expect(ui, "lambdaで");
        ui.choose(before, 0, 1);
        expect(ui, "lambdaで");
        ui.choose(ui.state.revision(), 0, -1);
        type(ui, "s3nifairuwohozonsuru");
        expect(ui, "AWS LambdaでAmazon S3にファイルを保存する");
        draw(ui, "aws");
        check(ui.key("Enter") && !ui.key("Enter"), "K06 Enter");
        expect(ui, "AWS LambdaでAmazon S3にファイルを保存する");
        ui.startSample("lamdbadedyanmodbwokoushinsuru.");
        for (int i = 0; i < 40; i++) ui.playStep();
        ui.key("F10");
        check(ui.field.getText().endsWith("lamdbadedyanmodbwokoushinsuru."), "K04");
        ui.key("F10");
        check(ui.field.getText().endsWith("AWS LambdaでAmazon DynamoDBを更新する。"), "補正");
        ui.choose(ui.state.revision(), 2, 0);
        draw(ui, "correction");
        ui.finish();
        // A replacement in the middle may be cancelled, including a selection
        // whose endpoints were inside a surrogate pair / ZWJ sequence.
        String family = "👨‍👩‍👧‍👦";
        ui.field.setText("左" + family + "右");
        ui.field.select(2, 4);
        type(ui, "s3");
        expect(ui, "左Amazon S3右");
        ui.key("Escape");
        expect(ui, "左" + family + "右");
        ui.field.setCaretPosition(1 + family.length());
        type(ui, "lambda");
        ui.field.select(1 + family.length(), 1 + family.length() + "AWS Lambda".length());
        type(ui, "eks");
        expect(ui, "左" + family + "Amazon EKS右");
        ui.key("Enter");
        ui.field.setCaretPosition(0);
        type(ui, "kyou");
        ui.field.setCaretPosition(ui.field.getDocument().getLength());
        type(ui, "kanji");
        expect(ui, "今日左" + family + "Amazon EKS右漢字");
        for (var listener : ui.field.getFocusListeners()) listener.focusLost(new FocusEvent(ui.field, FocusEvent.FOCUS_LOST));
        check(!ui.state.active(), "focus");
        ui.field.setText("");
        ui.field.setCaretPosition(0);
        type(ui, "Lamdba");
        ui.fix.doClick(0);
        expect(ui, "Lamdba");
        ui.fix.doClick(0);
        ui.shortName.doClick(0);
        expect(ui, "Lambda");
        ui.key("Escape");
        type(ui, "`a\\b\"c`");
        expect(ui, "`a\\b\"c`");
        ui.key("Escape");
        var shortcut = new KeyEvent(ui.field, KeyEvent.KEY_PRESSED, 0, InputEvent.CTRL_DOWN_MASK,
                                    KeyEvent.VK_C, 'C');
        for (var listener : ui.field.getKeyListeners()) listener.keyPressed(shortcut);
        check(!shortcut.isConsumed(), "shortcut");
        // Exercise the real controls after they have been reused across many revisions.
        ui.shortName.doClick(0);
        type(ui, "lambda");
        click(ui, "lambda");
        expect(ui, "lambda");
        type(ui, "de");
        expect(ui, "lambdaで");
        click(ui, "● lambda");
        click(ui, "固定を解除");
        expect(ui, "AWS Lambdaで");
        click(ui, "原文  F10");
        expect(ui, "lambdade");
        click(ui, "変換  F10");
        click(ui, "確定");
        type(ui, "AWS CloudFront");
        click(ui, "Amazon CloudFront");
        expect(ui, "AWS LambdaでAmazon CloudFront");
        click(ui, "取消");
        expect(ui, "AWS Lambdaで");
    }

    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            try (Uchitsugi ui = new Uchitsugi()) {
                exercise(ui);
                System.out.println("Swing 入力欄 OK（ヘッドレス、Rust 実プロセス）");
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
        });
    }
}
