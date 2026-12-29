// Opt-in Windows shell test. Only a fresh, uniquely named synthetic folder is recycled.
using System;
using System.IO;
using System.Windows.Forms;
using System.Threading;

class CleanupTest {
    [STAThread]
    static void Main() {
        string id = Guid.NewGuid().ToString("N");
        string root = Directory.CreateDirectory(Path.Combine("target", "cleanup-" + id)).FullName;
        string path = Directory.CreateDirectory(Path.Combine(root, "portable-" + id)).FullName;
        string control = Path.Combine(root, "control.txt");
        string marker = Path.Combine(path, "Freefall.exe");
        File.WriteAllText(control, id);
        File.WriteAllText(marker, id);
        File.WriteAllText(Path.Combine(path,"build-manifest.json"), "{\"commit\":\"" + new string('a',40) + "\"}");
        Cleanup.Retire(path, msg => DialogResult.No);
        if (File.ReadAllText(marker) != id) throw new Exception("No failed");
        Console.WriteLine("No passed");
        Cleanup.Retire(path, msg => DialogResult.Yes);
        if (Directory.Exists(path) || File.ReadAllText(control) != id) throw new Exception("Yes failed");
        dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("Shell.Application"));
        dynamic bin = shell.NameSpace(10);
        foreach (dynamic item in bin.Items()) {
            if (item.Name != Path.GetFileName(path) || bin.GetDetailsOf(item,1) != root) continue;
            Console.WriteLine("Recycle Bin and control passed");
            item.InvokeVerb("undelete");
            for (int i=0; i<100 && !File.Exists(marker); i++) Thread.Sleep(100);
            if (File.ReadAllText(marker) != id || File.ReadAllText(control) != id)
                throw new Exception("Restore failed");
            Console.WriteLine("Restore passed");
            return;
        }
        throw new Exception("Missing synthetic folder in Recycle Bin");
    }
}
