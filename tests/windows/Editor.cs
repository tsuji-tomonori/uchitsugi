// Synthetic WPF control test. Do not install, post keys to other windows,
// or modify the user's language list. All checks run in this process only.
using System;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

static class Editor {
    [DllImport("ProfileTest.dll")] static extern int ChooseKeyboard();
    [DllImport("ProfileTest.dll")] static extern int EditorKey(uint vk);

    static void Check(bool condition, string description) {
        if (!condition) throw new Exception(description);
    }

    static async Task Key(uint vk) {
        int handled = EditorKey(vk);
        Check(handled == 1, "TSF dispatch failed for synthetic key " + vk + ", result " + handled);
        await Task.Delay(16);
    }

    static async Task Test(Window window, TextBox box, PasswordBox secret) {
        window.Activate();
        box.Focus();
        Keyboard.Focus(box);
        await Task.Delay(300);
        Check(box.IsKeyboardFocused, "WPF did not focus the test field");
        int status = ChooseKeyboard();
        Console.WriteLine("WPF ActivateProfile 0x{0:X8}", status);
        Check(status == 0, "Failed to select the test profile");
        int ready = 0;
        for (int i = 0; i < 24; ++i) {
            await Task.Delay(100);
            ready = EditorKey(0);
            if (ready == 1) break;
        }
        Check(ready == 1, "No focused WPF context, result " + ready);
        box.Text = "🙂後";
        box.CaretIndex = 2;
        await Task.Delay(50);
        foreach (char key in "LAMBDADE") await Key(key);
        Check(box.Text == "🙂AWS Lambdaで後", "WPF mark did not match");
        await Key(8);
        await Key('E');
        await Key(121);
        Check(box.Text == "🙂lambdade後", "WPF raw keys did not match");
        await Key(121);
        await Key(13);
        Check(box.Text == "🙂AWS Lambdaで後" && EditorKey(13) == 0, "WPF commit mismatch");
        await Key('X');
        await Key(27);
        Check(box.Text == "🙂AWS Lambdaで後", "WPF cancel mismatch");
        Console.WriteLine("WPF TextBox: real TSF mark, edit, F10, single commit and cancel passed");
        secret.Focus();
        Keyboard.Focus(secret);
        await Task.Delay(150);
        Check(secret.IsKeyboardFocused, "WPF did not focus PasswordBox");
        // A protected field may detach the document entirely.
        int result = EditorKey('L');
        Check((result == 0 || result == -3) && secret.SecurePassword.Length == 0,
            "PasswordBox consumed the synthetic input, result " + result);
        Console.WriteLine("WPF PasswordBox: no edits, result {0}", result);
    }

    [STAThread]
    static int Main() {
        if (Environment.GetEnvironmentVariable("GITHUB_ACTIONS") != "true" ||
            Environment.GetEnvironmentVariable("RUNNER_ENVIRONMENT") != "github-hosted") return 2;
        var app = new Application();
        var stack = new StackPanel();
        var box = new TextBox { InputScope = new InputScope(), FontSize = 24, AcceptsReturn = true };
        box.InputScope.Names.Add(new InputScopeName(InputScopeNameValue.Default));
        var secret = new PasswordBox();
        stack.Children.Add(box);
        stack.Children.Add(secret);
        var window = new Window { Content = stack, Width = 540, Height = 156, Title = "Uchitsugi WPF fixture" };
        int result = 1;
        window.Loaded += async delegate {
            try {
                await Test(window, box, secret);
                result = 0;
            } catch (Exception ex) {
                Console.Error.WriteLine(ex.Message);
            } finally {
                app.Shutdown();
            }
        };
        app.Run(window);
        return result;
    }
}
