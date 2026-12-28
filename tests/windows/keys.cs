// A window that writes down every key it gets: keys.exe <title> <file>. Under the name of another program it stands in for that.
using System; using System.IO; using System.Runtime.InteropServices; using System.Windows.Forms;
class K : Form {
  readonly string to; K(string t, string f) { Text = t; to = f; Width = 500; Height = 300; KeyPreview = true; }
  // Windows keeps a program that nobody clicked on behind the one in front, so it clicks on itself.
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y); [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  protected override void OnShown(EventArgs e) { base.OnShown(e); TopMost = true; var p = PointToScreen(new System.Drawing.Point(200, 150)); SetCursorPos(p.X, p.Y); mouse_event(2, 0, 0, 0, IntPtr.Zero); mouse_event(4, 0, 0, 0, IntPtr.Zero); }
  protected override bool ProcessCmdKey(ref Message m, Keys k) { Say(m, k); return true; }
  protected override void WndProc(ref Message m) { if (m.Msg == 0x112 && ((int)m.WParam & 0xfff0) == 0xf100) return; base.WndProc(ref m); }
  void Say(Message m, Keys k) {
    int v = (int)(k & Keys.KeyCode); if (v >= 16 && v <= 18) return;
    File.AppendAllText(to, ((k & Keys.Control) != 0 ? "c" : "") + ((k & Keys.Alt) != 0 ? "a" : "") + ((k & Keys.Shift) != 0 ? "s" : "") + "," + v + "," + (((long)m.LParam >> 16) & 0x1ff).ToString("x") + "\n"); }
  [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
  [STAThread] static void Main(string[] a) { SetProcessDPIAware(); Application.Run(new K(a[0], a[1])); }
}
