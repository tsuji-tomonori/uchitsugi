// Off-screen timing includes a real local CLI round trip and a Swing paint.
// It cannot measure the OS input service, event queue or display scan-out.
import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.*;
import java.util.Arrays;
import java.util.Locale;
import javax.swing.*;

public final class ScreenLatency {
    private final BufferedImage image = new BufferedImage(960, 740, BufferedImage.TYPE_INT_RGB);

    private void paint(Uchitsugi ui) {
        ScreenTest.layout(ui.panel);
        Graphics2D g = image.createGraphics();
        ui.panel.printAll(g);
        g.dispose();
    }

    private static double percentile(long[] times, int pct) {
        return times[(times.length * pct + 99) / 100 - 1] / 1e6;
    }

    private void run(Uchitsugi ui, String text, int times, boolean report) {
        long[] duration = new long[text.length() * times];
        long[] update = new long[duration.length];
        long[] draw = new long[duration.length];
        int position = 0;
        for (int n = 0; n < times; n++) {
            for (int i = 0; i < text.length(); i++) {
                String key = text.substring(i, i + 1);
                long start = System.nanoTime();
                ScreenTest.type(ui, key);
                long changed = System.nanoTime();
                paint(ui);
                long done = System.nanoTime();
                update[position] = changed - start;
                draw[position] = done - changed;
                duration[position++] = done - start;
            }
            ScreenTest.check(ui.state.raw().equals(text), "打鍵の保持");
            ui.key("Escape");
            ScreenTest.expect(ui, "");
        }
        if (!report) return;
        Arrays.sort(duration);
        Arrays.sort(update);
        Arrays.sort(draw);
        System.out.printf(Locale.ROOT, "Swing 960×740  %d打 × %d回  p50 %.2f / p95 %.2f / p99 %.2f ms%n",
            text.length(), times, percentile(duration, 50), percentile(duration, 95), percentile(duration, 99));
        System.out.printf(Locale.ROOT, "  個別のp95  状態更新 %.2f ms  レイアウトと描画 %.2f ms%n",
            percentile(update, 95), percentile(draw, 95));
    }

    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            ScreenLatency bench = new ScreenLatency();
            try (Uchitsugi ui = new Uchitsugi()) {
                ui.panel.setSize(960, 740);
                bench.paint(ui);
                long start = System.nanoTime();
                ScreenTest.type(ui, "l");
                bench.paint(ui);
                System.out.printf(Locale.ROOT, "Swing 初回1打（起動・辞書初期化後） %.2f ms%n",
                    (System.nanoTime() - start) / 1e6);
                ui.key("Escape");
                String shortText = "lambdades3nifairuwohozonsuru";
                bench.run(ui, shortText, 2, false);
                bench.run(ui, shortText, 10, true);
                bench.run(ui, "lambdadedynamodbkarade-tawoshutokushi,cloudwatchniroguwoshutsuryokusuru.", 5, true);
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
        });
    }
}
