// A window that writes down every key it gets: keys.exe <title> <file>. Under the name of another program it stands in for that.
using System; using System.IO; using System.Windows.Forms;
class K : Form {
  readonly string to; K(string t, string f) { Text = t; to = f; Width = 500; Height = 300; KeyPreview = true; }
  protected override bool ProcessCmdKey(ref Message m, Keys k) { Say(m, k); return true; }
  protected override void WndProc(ref Message m) { if (m.Msg == 0x112 && ((int)m.WParam & 0xfff0) == 0xf100) return; base.WndProc(ref m); }
  void Say(Message m, Keys k) {
    int v = (int)(k & Keys.KeyCode); if (v >= 16 && v <= 18) return;
    File.AppendAllText(to, ((k & Keys.Control) != 0 ? "c" : "") + ((k & Keys.Alt) != 0 ? "a" : "") + ((k & Keys.Shift) != 0 ? "s" : "") + "," + v + "," + (((long)m.LParam >> 16) & 0x1ff).ToString("x") + "\n"); }
  [STAThread] static void Main(string[] a) { Application.Run(new K(a[0], a[1])); }
}
