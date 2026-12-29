// Standalone .NET Framework helper. No PowerShell or elevated privileges.
using System;
using System.Diagnostics;
using System.IO;
using System.Text.RegularExpressions;
using System.Windows.Forms;
using System.Web.Script.Serialization;
using Microsoft.VisualBasic.FileIO;

class Cleanup {
    const string Title = "Freefall Portable Cleanup";
    static void Check(string path) {
        if ((File.GetAttributes(path) & FileAttributes.ReparsePoint) != 0)
            throw new IOException("Links and junctions are not supported.");
    }
    static void ValidateTree(string path) {
        foreach (string entry in Directory.EnumerateFileSystemEntries(path)) {
            Check(entry);
            if (Directory.Exists(entry)) ValidateTree(entry);
        }
    }
    static string Validate(string path) {
        foreach (string name in new[]{"Freefall", "freefall-demo"})
            if (Process.GetProcessesByName(name).Length != 0)
                throw new IOException("Close Freefall first.");
        var folder = new DirectoryInfo(path);
        var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string models = Environment.GetEnvironmentVariable("OLLAMA_MODELS");
        foreach (string keep in new[] { Path.Combine(local,"Freefall"), Path.Combine(local,@"Programs\Freefall"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),".ollama"), models }) {
            if (String.IsNullOrWhiteSpace(keep)) continue;
            string protectedPath = Path.GetFullPath(keep).TrimEnd('\\') + "\\";
            string selected = folder.FullName.TrimEnd('\\') + "\\";
            if (selected.StartsWith(protectedPath, StringComparison.OrdinalIgnoreCase) ||
                protectedPath.StartsWith(selected, StringComparison.OrdinalIgnoreCase))
                throw new IOException("Protected directory.");
        }
        if (folder.Parent == null || new DriveInfo(folder.Root.FullName).DriveType != DriveType.Fixed ||
            folder.GetFiles("unins*.exe").Length != 0 || !File.Exists(Path.Combine(path,"Freefall.exe")))
            throw new IOException("Select an extracted Freefall Portable folder on a local drive.");
        for (var p = folder; p != null; p = p.Parent) Check(p.FullName);
        ValidateTree(path);
        var manifest = new FileInfo(Path.Combine(path,"build-manifest.json"));
        if (manifest.Length > 1048576) throw new IOException("Oversized manifest.");
        var data = new JavaScriptSerializer().Deserialize<System.Collections.Generic.Dictionary<string,object>>(
            File.ReadAllText(manifest.FullName));
        string commit = data["commit"] as string;
        if (commit == null || !Regex.IsMatch(commit, @"\A[a-fA-F0-9]{40}\z"))
            throw new IOException("Invalid build manifest.");
        return commit;
    }
    internal static void Retire(string path, Func<string, DialogResult> confirm) {
        string commit = Validate(path);
        if (confirm("Send the entire folder including Data and reports to Recycle Bin?\n" +
                    path + "\nBuild: " + commit) != DialogResult.Yes) return;
        if (Validate(path) != commit) throw new IOException("Build changed.");
        FileSystem.DeleteDirectory(path, UIOption.OnlyErrorDialogs, RecycleOption.SendToRecycleBin,
            UICancelOption.ThrowException);
    }
    [STAThread]
    static int Main() {
        try {
            Application.EnableVisualStyles();
            using (var picker = new FolderBrowserDialog()) {
                picker.Description = "Select one OLD extracted Freefall Portable folder. For installed copies use Windows Settings > Apps.";
                picker.ShowNewFolderButton = false;
                if (picker.ShowDialog() != DialogResult.OK) return 0;
                Retire(picker.SelectedPath, message => MessageBox.Show(message, Title,
                    MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2));
            }
            return 0;
        } catch (OperationCanceledException) { return 0; }
        catch (Exception e) {
            MessageBox.Show(e.Message, Title, MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }
}
