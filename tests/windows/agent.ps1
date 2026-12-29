# Runs in the VM: does what windows.py on the host asks for (files in the shared folder), and writes down what LiveSplit does.
param([string]$W)   # the shared folder of this test
Add-Type @'
using System; using System.IO; using System.IO.Pipes; using System.Net.Sockets; using System.Runtime.InteropServices; using System.Text; using System.Threading; using System.Diagnostics;
public static class A {
 [DllImport("user32")] static extern bool ClientToScreen(IntPtr h, ref P p); [DllImport("user32")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32")] static extern void mouse_event(uint f,int x,int y,int d,IntPtr e); [DllImport("user32")] static extern void keybd_event(byte v,byte s,uint f,IntPtr e);
 [DllImport("user32")] static extern uint MapVirtualKey(uint c,uint t); [DllImport("user32")] static extern bool SetForegroundWindow(IntPtr h); [DllImport("user32")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32")] static extern bool SetWindowPos(IntPtr h,IntPtr a,int x,int y,int w,int t,uint f); [DllImport("user32")] public static extern bool SetProcessDPIAware();
 [DllImport("kernel32")] static extern IntPtr OpenProcess(uint a,bool i,int p); [DllImport("kernel32")] static extern bool ReadProcessMemory(IntPtr h,IntPtr a,byte[] b,IntPtr n,out IntPtr r);
 struct P { public int x,y; }
 public static IntPtr win, mem; public static long baseAddress; public static int port;
 public static string Attach(int pid) { var p=Process.GetProcessById(pid); win=p.MainWindowHandle; mem=OpenProcess(0x10,false,pid); baseAddress=(long)p.MainModule.BaseAddress; SetWindowPos(win,(IntPtr)(-1),100,40,0,0,1); Front(); return baseAddress.ToString(); }
 public static void Front() { if(GetForegroundWindow()!=win) { keybd_event(0x12,0,0,IntPtr.Zero); SetForegroundWindow(win); keybd_event(0x12,0,2,IntPtr.Zero); Thread.Sleep(80); } }
 public static string Origin() { var p=new P(); ClientToScreen(win,ref p); return p.x+" "+p.y; }
 public static string Move(int x,int y) { Front(); var p=new P{x=x,y=y}; ClientToScreen(win,ref p); SetCursorPos(p.x,p.y); mouse_event(1,1,0,0,IntPtr.Zero); mouse_event(1,-1,0,0,IntPtr.Zero); return ""; }
 public static string Button(int b,bool down) { if(b==5) { if(down) mouse_event(0x800,0,0,-120,IntPtr.Zero); } else mouse_event(b==1?(down?2u:4u):(down?8u:16u),0,0,0,IntPtr.Zero); return ""; }
 public static string Key(int v,bool down) { Front(); keybd_event((byte)v,(byte)MapVirtualKey((uint)v,0),down?0u:2u,IntPtr.Zero); return ""; }
 public static string Read(long a,int n) { var b=new byte[n]; IntPtr r; return ReadProcessMemory(mem,(IntPtr)a,b,(IntPtr)n,out r) ? BitConverter.ToString(b).Replace("-","") : "error"; }
 public static string All(string f) { using(var s=new FileStream(f,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete)) return new StreamReader(s).ReadToEnd(); }
 static int Count(string s) { int n=0,i=0; while((i=s.IndexOf("LUA ",i))>=0){n++;i+=4;} return n; }
 public static string Lua(string log,string code,int ms) { int n=Count(All(log)); using(var u=new UdpClient()) { var b=Encoding.UTF8.GetBytes(code); u.Send(b,b.Length,"127.0.0.1",port); }
  for(int t=0;t<ms;t+=40) { var s=All(log); if(Count(s)>n) { int i=s.LastIndexOf("LUA "); int e=s.IndexOf('\n',i); if(e>0) return s.Substring(i+4,e-i-4).Trim(); } Thread.Sleep(40); } return "NO ANSWER"; }
 // LiveSplit loses a command that comes at once after connecting: it reads before it has set who gets the messages (CommandServer.AcceptPipeClient)
 public static string Ask(string s,int ms) { using(var c=new NamedPipeClientStream(".","LiveSplit",PipeDirection.InOut,PipeOptions.Asynchronous)) { c.Connect(ms); Thread.Sleep(300); var w=new StreamWriter(c,new UTF8Encoding(false)); w.AutoFlush=true; w.Write(s+"\r\n"); var t=new StreamReader(c).ReadLineAsync(); return t.Wait(ms) ? t.Result : "no answer"; } }
 // what LiveSplit does, in the format of the test host
 public static volatile bool stop;
 public static void Watch(string dir) { new Thread(()=>{ var t0=Stopwatch.StartNew(); string outf=dir+"\\host.txt"; Action<string> say=s=>{ for(int k=0;k<20;k++) try { File.AppendAllText(outf,string.Format(System.Globalization.CultureInfo.InvariantCulture,"{0,9:0.000} {1}\n",t0.Elapsed.TotalSeconds,s)); return; } catch(IOException) { Thread.Sleep(5); } };
  try { using(var pipe=new NamedPipeClientStream(".","LiveSplit",PipeDirection.InOut)) { pipe.Connect(20000); Thread.Sleep(300); var w=new StreamWriter(pipe,new UTF8Encoding(false)); w.AutoFlush=true; var r=new StreamReader(pipe);
   Func<string,string> ask=s=>{ var q=Stopwatch.StartNew(); w.Write(s+"\r\n"); var l=r.ReadLine(); if(q.ElapsedMilliseconds>250) say("  LiveSplit answered after "+q.ElapsedMilliseconds+" ms"); return l; };
   int att=int.Parse(ask("getattemptcount")), idx=-1; bool run=false; say("  connected to LiveSplit");
   while(!stop) { int a=int.Parse(ask("getattemptcount")), i=int.Parse(ask("getsplitindex"));
    if(a>att) { if(run) say("RESET"); say("START"); run=true; idx=0; att=a; } else if(run && i<0) { say("RESET"); run=false; idx=-1; }
    if(run && i>idx) { for(;idx<i;idx++) say((idx<i-1?"SKIP ":"SPLIT ")+idx); } else if(run && i>=0 && i<idx) { idx=i; say("UNDO "+i); }
    string d=dir+"\\splits.lss.do"; if(File.Exists(d)) { string c=All(d).Trim(); File.Delete(d); w.Write(c+"\r\n"); }
    Thread.Sleep(10); } } } catch(Exception e) { say("CRASH "+e.Message); } }){IsBackground=true}.Start(); }
}
'@
[A]::SetProcessDPIAware() | Out-Null
$host.UI.RawUI.WindowTitle = 'autosplitter test (Claude)'
while (-not (Test-Path "$W\stop")) {
  foreach ($f in [IO.Directory]::GetFiles($W, 'c*.ps1') | sort) {
    $c = [IO.File]::ReadAllText($f); $o = $f -replace 'ps1$', 'out'; [IO.File]::Delete($f)
    try { $r = (& ([scriptblock]::Create($c)) 2>&1 | Out-String -Width 4000).Trim() } catch { $r = "ERR $_" }
    [IO.File]::WriteAllText("$o.t", $r); [IO.File]::Move("$o.t", $o)
  }
  Start-Sleep -Milliseconds 15
}
[A]::stop = $true
