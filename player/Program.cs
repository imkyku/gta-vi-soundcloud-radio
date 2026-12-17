using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using System.Diagnostics;
using System.Text;
using System.Text.Json;

namespace CloudPlayer;

internal static class Program
{
    [STAThread]
    static void Main(string[] args)
    {
        ApplicationConfiguration.Initialize();
        int parent = 0;
        if (args.Length != 0 && (args.Length != 2 || args[0] != "--radio" ||
            !int.TryParse(args[1],out parent) || parent < 1)) return;
        using var single = new Mutex(true, @"Local\CloudRadioMini_v1", out bool owner);
        if (!owner) {
            MessageBox.Show("Плеер уже открыт. Дважды нажмите его значок в трее. Перед запуском игры закройте режим проверки.",
                "Cloud Radio");
            return;
        }
        Application.Run(new Player(parent));
    }
}

internal sealed class Player : Form
{
    const string Home = "https://cloud-radio.example/index.html";
    const int CoverHexLength = 256 * 256 * 4 * 2;
    readonly WebView2 view = new() { Dock = DockStyle.Fill };
    readonly NotifyIcon tray = new();
    readonly int parent;
    readonly StreamWriter? channel;
    readonly string profile = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "CloudRadio", "Profile");
    bool loaded, exiting, configured, art;
    string mode = "off";

    internal Player(int parent)
    {
        this.parent = parent;
        Text = parent == 0 ? "Cloud Radio · Проверка" : "Cloud Radio";
        ClientSize = new Size(530,525);
        MinimumSize = new Size(450,530);
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = Color.FromArgb(21,21,24);
        Icon = new Icon(Path.Combine(AppContext.BaseDirectory,"www","radio.ico"));
        Controls.Add(view);
        if (parent != 0) {
            channel = new StreamWriter(Console.OpenStandardOutput(),new UTF8Encoding(false)) { AutoFlush = true };
            tray.Icon = Icon;
            tray.Text = "Cloud Radio · SoundCloud";
            tray.DoubleClick += (_,_) => Reveal();
            var menu = new ContextMenuStrip();
            menu.Items.Add("Открыть плеер",null,(_,_) => Reveal());
            menu.Items.Add("Завершить до перезапуска игры",null,(_,_) => ExitNow());
            tray.ContextMenuStrip = menu;
            tray.Visible = true;
            if (File.Exists(Path.Combine(profile,"configured"))) {
                WindowState = FormWindowState.Minimized;
                ShowInTaskbar = false;
            }
        }
        Shown += Start;
        Resize += (_,_) => SyncWebViewVisibility();
        VisibleChanged += (_,_) => SyncWebViewVisibility();
        FormClosing += (_, e) => {
            if (parent != 0 && !exiting && e.CloseReason == CloseReason.UserClosing) {
                e.Cancel = true;
                Hide();
            }
        };
        FormClosed += (_,_) => { tray.Visible = false; tray.Dispose(); };
    }

    void ExitNow() { exiting = true; Close(); }
    void Reveal() { ShowInTaskbar = true; Show(); WindowState = FormWindowState.Normal; Activate(); }
    void SyncWebViewVisibility()
    {
        if (view.CoreWebView2 != null)
            view.Visible = Visible && WindowState != FormWindowState.Minimized;
    }

    void Dispatch(Action a)
    {
        try { if (!IsDisposed && IsHandleCreated) BeginInvoke(a); }
        catch (InvalidOperationException) { }
    }

    void Listen()
    {
        try {
            using var input = new StreamReader(Console.OpenStandardInput(),Encoding.UTF8);
            while (input.ReadLine() is string line) {
                if (line == "quit") break;
                Dispatch(() => ControlPlayer(line));
            }
        } catch (IOException) { }
        Dispatch(ExitNow);
    }

    void ControlPlayer(string line)
    {
        switch (line) {
            case "art": art = true; break;
            case "live": case "arm": case "off": mode = line; break;
            case "next": case "prev": if (mode != "live") return; break;
            default: return;
        }
        if (loaded) view.CoreWebView2.PostWebMessageAsString(line);
    }

    void Send(object message)
    {
        try { channel?.WriteLine(JsonSerializer.Serialize(message)); }
        catch (IOException) { Dispatch(ExitNow); }
    }

    async void Start(object? sender, EventArgs e)
    {
        try {
            if (parent != 0) {
                _ = Task.Run(Listen);
                _ = Task.Run(async () => {
                    try {
                        using var process = Process.GetProcessById(parent);
                        await process.WaitForExitAsync();
                    } catch (Exception) { }
                    Dispatch(ExitNow);
                });
            }
            Directory.CreateDirectory(profile);
            var options = new CoreWebView2EnvironmentOptions("--autoplay-policy=no-user-gesture-required");
            var env = await CoreWebView2Environment.CreateAsync(null,profile,options);
            if (IsDisposed) return;
            await view.EnsureCoreWebView2Async(env);
            if (IsDisposed) return;
            var web = view.CoreWebView2;
            if (parent != 0 && WindowState == FormWindowState.Minimized) Hide();
            SyncWebViewVisibility();
            Send(new { kind="engine", pid=web.BrowserProcessId });
            web.Settings.AreHostObjectsAllowed = false;
            web.Settings.AreDevToolsEnabled = false;
            web.Settings.AreDefaultContextMenusEnabled = false;
            web.Settings.AreBrowserAcceleratorKeysEnabled = false;
            web.Settings.AreDefaultScriptDialogsEnabled = false;
            web.SetVirtualHostNameToFolderMapping("cloud-radio.example",Path.Combine(AppContext.BaseDirectory,"www"),
                CoreWebView2HostResourceAccessKind.Deny);
            web.PermissionRequested += (_,a) => a.State = CoreWebView2PermissionState.Deny;
            web.DownloadStarting += (_,a) => a.Cancel = true;
            web.NewWindowRequested += (_,a) => {
                a.Handled = true;
                if (a.IsUserInitiated && Uri.TryCreate(a.Uri,UriKind.Absolute,out var url) &&
                    url.Scheme == "https" && url.Host == "soundcloud.com" && url.IsDefaultPort && url.UserInfo == "") {
                    try { Process.Start(new ProcessStartInfo(url.AbsoluteUri) { UseShellExecute = true }); }
                    catch (Exception) { }
                }
            };
            web.NavigationStarting += (_,a) => { if (a.Uri != Home) a.Cancel = true; };
            web.WebMessageReceived += Message;
            web.ProcessFailed += (_,a) => Send(new {kind="error", message=a.ProcessFailedKind.ToString()});
            web.Navigate(Home);
        } catch (Exception ex) {
            if (IsDisposed) return;
            Send(new {kind="error", message="WebView2 startup failed"});
            MessageBox.Show("Не удалось открыть плеер. Проверьте Microsoft Edge WebView2 Runtime.\n"+ex.Message,Text);
            ExitNow();
        }
    }

    void Message(object? sender,CoreWebView2WebMessageReceivedEventArgs e)
    {
        if (e.Source != Home) return;
        try {
            var json = e.WebMessageAsJson;
            if (json.Length > CoverHexLength + 4096) return;
            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;
            string Field(string key,int max = 180) {
                if (!root.TryGetProperty(key,out var v) || v.ValueKind != JsonValueKind.String) return "";
                var s = v.GetString() ?? "";
                return s.Length <= max ? s : "";
            }
            string kind = Field("kind");
            switch (kind) {
                case "boot":
                    loaded = true;
                    view.CoreWebView2.PostWebMessageAsString(parent == 0 ? "preview" : "radio");
                    if (art) ControlPlayer("art");
                    if (parent != 0) ControlPlayer(mode);
                    break;
                case "saved":
                    configured = true;
                    try { File.WriteAllText(Path.Combine(profile,"configured"),"1"); } catch (IOException) { }
                    break;
                case "empty":
                    if (parent != 0) Reveal();
                    break;
                case "hide":
                    if (parent != 0 && configured) Hide();
                    break;
                case "track":
                    Send(new {kind, id=Field("id"), title=Field("title",512), artist=Field("artist",512)});
                    break;
                case "state":
                    Send(new {kind,playing=root.TryGetProperty("playing",out var p) && p.ValueKind==JsonValueKind.True});
                    break;
                case "cover_rgba":
                    if (art) {
                        var hex = Field("hex", CoverHexLength);
                        if (hex.Length == CoverHexLength) Send(new {kind,id=Field("id"),hex});
                    }
                    break;
                case "ready": Send(new {kind}); break;
                case "error":
                    Send(new {kind,message=Field("message")});
                    if (parent != 0 && !Visible) {
                        tray.ShowBalloonTip(4000,"Cloud Radio","Проверьте ссылку и подключение в плеере.",ToolTipIcon.Warning);
                    }
                    break;
            }
        } catch (JsonException) { } catch (InvalidOperationException) { }
    }
}
