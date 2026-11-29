using System;
using System.Windows.Forms;

namespace SpotlightGallery {
  internal static class Program {
    /// <summary>
    /// The main entry point for the application.
    /// </summary>
    [STAThread]
    static void Main() {
      // https://stackoverflow.com/a/52074624
      if ( Environment.OSVersion.Version.Major >= 6 ) {
        SetProcessDPIAware();
      }

      Application.EnableVisualStyles();
      Application.SetCompatibleTextRenderingDefault( false );
      Application.Run( new Form1() );
    }

    [System.Runtime.InteropServices.DllImport( "user32.dll" )]
    private static extern bool SetProcessDPIAware();
  }
}
