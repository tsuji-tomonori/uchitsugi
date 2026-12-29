// Run with JDK 17+ from the project root: java tools/Uchitsugi.java
import java.awt.*;
import java.awt.event.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;
import javax.swing.*;
import javax.swing.border.EmptyBorder;
import javax.swing.text.*;

/** A local Swing host for the Rust session. It never sends the surrounding document. */
public final class Uchitsugi implements AutoCloseable {
    record Piece(int start, int end, int from, int to, String kind, boolean locked, String[] choices) {}
    record Frame(long revision, boolean handled, boolean cancelled, String commit,
                 String raw, String preedit, int anchor, int cursor, boolean plain, Piece[] pieces) {
        boolean active() { return !raw.isEmpty(); }
    }

    private final Process child;
    private final BufferedReader output;
    private final PrintWriter input;
    Frame state;
    private int mark, end;
    private String original = "";
    private int selected = -1;
    private final Timer replay;
    private String sample = "";
    private int offset;
    private static final Pattern CLUSTER = Pattern.compile("\\X");
    static final Color PAPER = new Color(0xf3f4f0), INK = new Color(0x182d30),
        MUTED = new Color(0x516768), TEAL = new Color(0x006b63), PALE = new Color(0xdaf2e9),
        RUST = new Color(0xad4518), PEACH = new Color(0xffe7d6), WHITE = Color.WHITE;
    static final String FAMILY = family();
    final JPanel panel = new JPanel(new BorderLayout(0, 18));
    final JTextArea field = new JTextArea(5, 30) {
        @Override public void paste() { finish(); normalizeSelection(); super.paste(); }
        @Override public void cut() { finish(); normalizeSelection(); super.cut(); }
    };
    final JCheckBox fix = option("誤字補正", true), shortName = option("短縮名", false);
    private final JLabel mode = label("", 13, TEAL), count = label("", 13, MUTED);
    private final JTextField raw = new JTextField();
    private final JPanel parts = row(), choices = row();
    private final JScrollPane partsScroll = horizontal(parts);
    private final JLabel empty = label("ここに未確定の文節を表示します", 14, MUTED);
    private final JLabel candidates = label("候補   ", 13, MUTED);
    private final Highlighter.HighlightPainter converted = new DefaultHighlighter.DefaultHighlightPainter(PALE);
    private final Highlighter.HighlightPainter suggested = new DefaultHighlighter.DefaultHighlightPainter(PEACH);
    private boolean scrolling;
    private final JButton toggle = button("原文  F10", PALE, TEAL);
    private final JButton commit = button("確定", TEAL, WHITE);
    private final JButton cancel = button("取消", PAPER, MUTED);

    Uchitsugi() throws IOException {
        String binary = System.getProperty("os.name").startsWith("Windows") ? "uchitsugi.exe" : "uchitsugi";
        child = new ProcessBuilder(Path.of("target", "release", binary).toAbsolutePath().toString(), "--view").start();
        output = child.inputReader(StandardCharsets.UTF_8);
        input = new PrintWriter(child.getOutputStream(), true, StandardCharsets.UTF_8);
        state = request("\"op\":\"focus\",\"context\":\"prose\"");
        replay = new Timer(78, e -> playStep());
        build();
        installKeys();
        refresh();
    }

    private String[] receive() throws IOException {
        String line = output.readLine();
        if (line == null) throw new EOFException("エンジンとの接続が切れました");
        return line.split("\t", -1);
    }

    private Frame request(String command) {
        input.println("{" + command + "}");
        try {
            String[] h = receive();
            if (h.length != 10) throw new IOException("エンジンの応答形式が違います");
            Piece[] pieces = new Piece[Integer.parseInt(h[9])];
            for (int i = 0; i < pieces.length; i++) {
                String[] p = receive();
                pieces[i] = new Piece(Integer.parseInt(p[0]), Integer.parseInt(p[1]),
                    Integer.parseInt(p[2]), Integer.parseInt(p[3]), p[4], Boolean.parseBoolean(p[5]),
                    Arrays.copyOfRange(p, 6, p.length));
            }
            return new Frame(Long.parseLong(h[0]), Boolean.parseBoolean(h[1]), Boolean.parseBoolean(h[2]),
                h[3], h[4], h[5], Integer.parseInt(h[6]), Integer.parseInt(h[7]),
                Boolean.parseBoolean(h[8]), pieces);
        } catch (IOException err) {
            field.setEditable(false);
            mode.setText("エンジン停止");
            throw new UncheckedIOException(err);
        }
    }

    // Snap to extended grapheme boundaries in the host, including ZWJ emoji.
    private void normalizeSelection() {
        String text = field.getText();
        int a = field.getSelectionStart(), b = field.getSelectionEnd();
        var it = CLUSTER.matcher(text);
        while (it.find() && it.start() < b) {
            if (it.start() < a && a < it.end()) {
                if (a == b) a = b = it.end();
                else a = it.start();
            }
            if (it.start() < b && b < it.end()) b = it.end();
        }
        field.select(a, b);
    }

    private void syncCaret() {
        if (!state.active()) return;
        int a = field.getCaret().getMark(), b = field.getCaret().getDot();
        if (Math.min(a,b) < mark || Math.max(a,b) > end) {
            int oldEnd = end;
            finish();
            int delta = end - oldEnd;
            field.setCaretPosition(a >= oldEnd ? a + delta : a);
            field.moveCaretPosition(b >= oldEnd ? b + delta : b);
        } else if (a != mark + state.anchor || b != mark + state.cursor) {
            state = request("\"op\":\"select_display\",\"anchor\":" + (a-mark) + ",\"cursor\":" + (b-mark));
        }
    }

    private void apply(Frame next) {
        if (!state.active() && next.active()) {
            normalizeSelection();
            mark = field.getSelectionStart();
            end = field.getSelectionEnd();
            original = field.getText().substring(mark, end);
        }
        if (state.active() || next.active()) {
            String visible = next.active() ? next.preedit : next.cancelled ? original : next.commit;
            String previous = state.active() ? state.preedit : original;
            if (!visible.equals(previous)) {
                // Extending a composition usually changes only the last few characters.
                int prefix = 0;
                while (prefix < previous.length() && prefix < visible.length()
                       && previous.charAt(prefix) == visible.charAt(prefix)) prefix++;
                if (prefix > 0 && Character.isHighSurrogate(visible.charAt(prefix-1))) prefix--;
                field.replaceRange(visible.substring(prefix), mark + prefix, end);
            }
            end = mark + visible.length();
            if (next.active()) {
                field.setCaretPosition(mark + next.anchor);
                field.moveCaretPosition(mark + next.cursor);
            } else {
                if (next.cancelled) field.select(mark, end);
                else field.setCaretPosition(end);
                original = "";
            }
        }
        state = next;
        refresh();
    }

    boolean key(String key) {
        syncCaret();
        if (!state.active() && !key.equals("F10") && key.length() > 1) return false;
        selected = -1;
        String escaped = key.replace("\\", "\\\\").replace("\"", "\\\"");
        Frame reply = request("\"op\":\"key\",\"key\":\"" + escaped + "\"");
        if (reply.handled) apply(reply);
        return reply.handled;
    }

    void finish() {
        replay.stop();
        if (state.active()) apply(request("\"op\":\"commit\""));
    }

    void options() {
        replay.stop();
        apply(request("\"op\":\"options\",\"raw\":" + state.plain + ",\"fix\":" + fix.isSelected()
                      + ",\"short\":" + shortName.isSelected()));
        field.requestFocusInWindow();
    }

    void choose(long revision, int index, int choice) {
        replay.stop();
        String op = choice < 0 ? "\"op\":\"unlock\"" : "\"op\":\"choose\",\"choice\":" + choice;
        Frame reply = request(op + ",\"revision\":" + revision + ",\"segment\":" + index);
        if (reply.handled) {
            selected = index;
            apply(reply);
        }
        field.requestFocusInWindow();
    }

    void startSample(String value) {
        finish();
        if (state.plain) key("F10");
        if (field.getDocument().getLength() > 0) field.append("\n");
        field.setCaretPosition(field.getDocument().getLength());
        sample = value;
        offset = 0;
        field.requestFocusInWindow();
        replay.start();
    }

    void playStep() {
        if (offset < sample.length()) key(sample.substring(offset, ++offset));
        if (offset >= sample.length()) replay.stop();
    }

    private void installKeys() {
        field.addKeyListener(new KeyAdapter() {
            boolean consumedEnter;
            @Override public void keyPressed(KeyEvent e) {
                replay.stop();
                consumedEnter = false;
                if (e.isControlDown() || e.isAltDown() || e.isMetaDown() || e.isShiftDown()) {
                    if ((e.isMetaDown() || e.isControlDown()) && e.getKeyCode() != KeyEvent.VK_C) finish();
                    return;
                }
                String name = switch (e.getKeyCode()) {
                    case KeyEvent.VK_F10 -> "F10";
                    case KeyEvent.VK_ESCAPE -> "Escape";
                    case KeyEvent.VK_ENTER -> "Enter";
                    case KeyEvent.VK_BACK_SPACE -> "Backspace";
                    case KeyEvent.VK_DELETE -> "Delete";
                    case KeyEvent.VK_LEFT -> "Left";
                    case KeyEvent.VK_RIGHT -> "Right";
                    case KeyEvent.VK_HOME -> "Home";
                    case KeyEvent.VK_END -> "End";
                    default -> null;
                };
                if (name != null && key(name)) {
                    consumedEnter = name.equals("Enter");
                    e.consume();
                }
            }
            @Override public void keyTyped(KeyEvent e) {
                if (e.isControlDown() || e.isAltDown() || e.isMetaDown()) return;
                char c = e.getKeyChar();
                if (c >= ' ' && c <= '~') {
                    if (key(String.valueOf(c))) e.consume();
                } else if (consumedEnter && (c == '\n' || c == '\r')) e.consume();
                else if (c > '~' && c != 127) finish();
            }
        });
        field.addMouseListener(new MouseAdapter() {
            @Override public void mousePressed(MouseEvent e) { replay.stop(); }
            @Override public void mouseReleased(MouseEvent e) { syncCaret(); refresh(); }
        });
        field.addFocusListener(new FocusAdapter() {
            @Override public void focusLost(FocusEvent e) { finish(); }
        });
        field.enableInputMethods(false);
    }

    private static String family() {
        var available = Arrays.asList(GraphicsEnvironment.getLocalGraphicsEnvironment().getAvailableFontFamilyNames());
        for (String s : new String[]{"Noto Sans CJK JP", "Hiragino Sans", "Yu Gothic UI", "Meiryo UI", "IPAGothic"})
            if (available.contains(s)) return s;
        return Font.SANS_SERIF;
    }
    private static Font font(int n) { return new Font(FAMILY, Font.PLAIN, n); }
    private static JLabel label(String value, int n, Color color) {
        JLabel l = new JLabel();
        l.putClientProperty("html.disable", true);
        l.setText(value);
        l.setFont(font(n));
        l.setForeground(color);
        return l;
    }
    private static JCheckBox option(String value, boolean checked) {
        JCheckBox b = new JCheckBox(value, checked);
        b.setOpaque(false);
        b.setForeground(INK);
        b.setFont(font(14));
        b.setFocusable(false);
        return b;
    }
    private static JButton button(String value, Color bg, Color fg) {
        JButton b = new JButton();
        b.putClientProperty("html.disable", true);
        b.setText(value);
        b.setFocusable(false);
        b.setBackground(bg);
        b.setForeground(fg);
        b.setFont(font(14));
        b.setOpaque(true);
        b.setBorder(new EmptyBorder(8, 14, 8, 14));
        b.setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
        return b;
    }
    private static JPanel row() {
        JPanel p = new JPanel(new FlowLayout(FlowLayout.LEADING, 6, 2));
        p.setOpaque(false);
        return p;
    }
    private static JPanel bar(Component left, Component right) {
        JPanel p = new JPanel(new BorderLayout(8, 0));
        p.setOpaque(false);
        p.add(left, BorderLayout.WEST);
        p.add(right, BorderLayout.EAST);
        return p;
    }
    private static JScrollPane horizontal(JPanel line) {
        JScrollPane sc = new JScrollPane(line, JScrollPane.VERTICAL_SCROLLBAR_NEVER,
                                        JScrollPane.HORIZONTAL_SCROLLBAR_AS_NEEDED);
        sc.setPreferredSize(new Dimension(60, 61));
        sc.getViewport().setBackground(WHITE);
        sc.setBorder(null);
        return sc;
    }

    private void build() {
        panel.setBackground(PAPER);
        panel.setBorder(new EmptyBorder(24, 32, 24, 32));
        JPanel brand = row();
        JLabel title = label("打継", 32, INK);
        title.setFont(font(32).deriveFont(Font.BOLD));
        brand.add(title);
        brand.add(label("  UCHITSUGI  /  IME", 14, MUTED));
        brand.add(label("    端末内で変換", 13, TEAL));
        JPanel header = new JPanel(new BorderLayout(0, 8));
        header.setOpaque(false);
        header.add(bar(brand, mode), BorderLayout.NORTH);
        header.add(label("半角英数のまま入力するか、下の例文を再生してください。", 15, MUTED));
        panel.add(header, BorderLayout.NORTH);

        JPanel editor = new JPanel(new BorderLayout(0, 12));
        editor.setBackground(WHITE);
        editor.setBorder(new EmptyBorder(15, 20, 14, 20));
        JPanel controls = row(), actions = row();
        controls.add(toggle);
        controls.add(fix);
        controls.add(shortName);
        actions.add(count);
        actions.add(cancel);
        actions.add(commit);
        editor.add(bar(controls, actions), BorderLayout.NORTH);
        fix.addActionListener(e -> options());
        shortName.addActionListener(e -> options());
        toggle.addActionListener(e -> { replay.stop(); key("F10"); field.requestFocusInWindow(); });
        commit.addActionListener(e -> { finish(); field.requestFocusInWindow(); });
        cancel.addActionListener(e -> { replay.stop(); key("Escape"); field.requestFocusInWindow(); });

        field.setFont(font(23));
        field.setForeground(INK);
        field.setCaretColor(TEAL);
        field.setSelectionColor(new Color(0x9ddad1));
        field.setLineWrap(true);
        field.setWrapStyleWord(false);
        field.setMargin(new Insets(8, 8, 12, 8));
        JScrollPane sc = new JScrollPane(field);
        sc.setBorder(null);
        editor.add(sc, BorderLayout.CENTER);

        JPanel bottom = new JPanel(new BorderLayout(0, 10));
        bottom.setOpaque(false);
        raw.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 15));
        raw.setEditable(false);
        raw.setFocusable(false);
        raw.setBackground(PAPER);
        raw.setForeground(INK);
        raw.setBorder(new EmptyBorder(10, 12, 10, 12));
        JPanel keys = new JPanel(new BorderLayout(12, 0));
        keys.setOpaque(false);
        keys.add(label("入力キー", 13, MUTED), BorderLayout.WEST);
        keys.add(raw);
        bottom.add(keys, BorderLayout.NORTH);
        JPanel picker = new JPanel(new GridLayout(2, 1));
        picker.setOpaque(false);
        picker.add(partsScroll);
        picker.add(horizontal(choices));
        bottom.add(picker);
        bottom.add(label("文節を選ぶと候補が表示されます。候補を押すと固定します。橙色は補正・提案です。", 13, MUTED),
                   BorderLayout.SOUTH);
        editor.add(bottom, BorderLayout.SOUTH);
        panel.add(editor);

        JPanel footer = new JPanel(new BorderLayout(0, 12));
        footer.setOpaque(false);
        footer.add(label("Enter  確定　　 Esc  取消　　 Backspace  1打戻す　　 F10  原文と変換の切り替え", 14, MUTED),
                   BorderLayout.NORTH);
        JPanel examples = row();
        examples.add(label("例文を再生  ", 14, INK));
        String[][] samples = {
            {"AWS と日本語", "lambdades3nifairuwohozonsuru"},
            {"誤字の補正", "lamdbadedyanmodbwokoushinsuru."},
            {"日本語", "kyouhaiitenkidesu."},
            {"技術用語", "pythondefastapiwotsukuru."},
            {"英文", "We use AWS Lambda."}
        };
        for (String[] example : samples) {
            JButton b = button("▶  " + example[0], WHITE, TEAL);
            b.addActionListener(e -> startSample(example[1]));
            examples.add(b);
        }
        footer.add(examples);
        panel.add(footer, BorderLayout.SOUTH);
    }

    // Retain Swing controls across consecutive frames, but bind every action
    // to the revision that supplied this particular set of candidates.
    private static void chip(JPanel row, int slot, String value, Color bg, Color fg, ActionListener action) {
        JButton b;
        if (row.getComponentCount() > slot) {
            b = (JButton) row.getComponent(slot);
            b.getModel().setArmed(false);
            for (ActionListener old : b.getActionListeners()) b.removeActionListener(old);
            if (!value.equals(b.getText())) b.setText(value);
            if (!bg.equals(b.getBackground())) b.setBackground(bg);
            if (!fg.equals(b.getForeground())) b.setForeground(fg);
        } else {
            b = button(value, bg, fg);
            row.add(b);
        }
        b.addActionListener(action);
    }

    private static void trim(JPanel row, int length) {
        while (row.getComponentCount() > length) row.remove(row.getComponentCount() - 1);
        row.revalidate();
        row.repaint();
    }

    private void refresh() {
        if (!raw.getText().equals(state.raw)) raw.setText(state.raw);
        raw.setCaretPosition(state.raw.length());
        mode.setText(state.plain ? "原文モード" : state.active() ? "●  変換中" : "入力待ち");
        toggle.setText(state.plain ? "変換  F10" : "原文  F10");
        commit.setEnabled(state.active());
        cancel.setEnabled(state.active());
        count.setText(state.raw.length() + " 打  ");
        Highlighter highlighter = field.getHighlighter();
        highlighter.removeAllHighlights();
        long revision = state.revision;
        int last = -1;
        for (int i = 0; i < state.pieces.length; i++) {
            Piece p = state.pieces[i];
            if (p.choices.length > 1 && p.from <= state.cursor) last = i;
        }
        int active = selected >= 0 && selected < state.pieces.length ? selected : last;
        int slots = 0, options = 0, start = 0;
        if (empty.getParent() != null) parts.remove(empty);
        for (int i = 0; i < state.pieces.length; i++) {
            Piece p = state.pieces[i];
            boolean special = p.kind.equals("Correction") || p.kind.equals("Suggestion");
            boolean endOfRun = i + 1 == state.pieces.length;
            if (!endOfRun) {
                String after = state.pieces[i+1].kind;
                endOfRun = special != (after.equals("Correction") || after.equals("Suggestion"));
            }
            if (endOfRun) {
                try {
                    highlighter.addHighlight(mark + start, mark + p.to, special ? suggested : converted);
                } catch (BadLocationException ex) { throw new IllegalStateException(ex); }
                start = p.to;
            }
            if (p.choices.length < 2) continue;
            int index = i;
            chip(parts, slots++, (p.locked ? "● " : "") + p.choices[0],
                i == active ? (special ? RUST : TEAL) : special ? PEACH : PAPER,
                i == active ? WHITE : special ? RUST : INK, e -> {
                    if (state.revision == revision) {
                        replay.stop();
                        selected = index;
                        refresh();
                        field.requestFocusInWindow();
                    }
                });
        }
        if (active >= 0) {
            Piece p = state.pieces[active];
            if (candidates.getParent() == null) choices.add(candidates);
            options++;
            for (int j = 0; j < p.choices.length; j++) {
                int index = j;
                chip(choices, options++, p.choices[j], j == 0 ? PALE : PAPER, INK,
                     e -> choose(revision, active, index));
            }
            if (p.locked) chip(choices, options++, "固定を解除", PEACH, RUST, e -> choose(revision, active, -1));
        }
        trim(parts, slots);
        trim(choices, options);
        if (slots == 0) parts.add(empty);
        if (selected < 0 && !scrolling) {
            scrolling = true;
            SwingUtilities.invokeLater(() -> {
                scrolling = false;
                if (selected < 0) {
                    JScrollBar bar = partsScroll.getHorizontalScrollBar();
                    bar.setValue(bar.getMaximum());
                }
            });
        }
    }

    @Override public void close() {
        replay.stop();
        input.close();
        child.destroy();
    }

    public static void main(String[] args) {
        SwingUtilities.invokeLater(() -> {
            try {
                Uchitsugi ui = new Uchitsugi();
                JFrame frame = new JFrame("打継  |  Uchitsugi IME");
                frame.setContentPane(ui.panel);
                frame.setDefaultCloseOperation(WindowConstants.DISPOSE_ON_CLOSE);
                frame.addWindowListener(new WindowAdapter() {
                    @Override public void windowClosed(WindowEvent event) { ui.close(); }
                });
                frame.setMinimumSize(new Dimension(820, 640));
                frame.setSize(960, 740);
                frame.setLocationRelativeTo(null);
                frame.setVisible(true);
                ui.field.requestFocusInWindow();
            } catch (IOException ex) {
                JOptionPane.showMessageDialog(null, "プロジェクト直下で cargo build --release --locked を実行してください。");
            }
        });
    }
}
