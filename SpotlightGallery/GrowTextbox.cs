using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// https://stackoverflow.com/a/9509195/9182265
public class GrowTextbox : TextBox {
  private bool mGrowing;
  public GrowTextbox() {
    this.AutoSize = false;
    this.GotFocus += OnGotFocus;
  }
  public void resizeLabel() {
    if ( mGrowing ) return;
    try {
      mGrowing = true;
      Size size = new Size( this.Width, Int32.MaxValue );
      size = TextRenderer.MeasureText( this.Text, this.Font, size, TextFormatFlags.WordBreak );
      this.Height = size.Height;
    } finally {
      mGrowing = false;
    }
  }
  protected override void OnTextChanged( EventArgs e ) {
    base.OnTextChanged( e );
    resizeLabel();
  }
  protected override void OnFontChanged( EventArgs e ) {
    base.OnFontChanged( e );
    resizeLabel();
  }
  protected override void OnSizeChanged( EventArgs e ) {
    base.OnSizeChanged( e );
    resizeLabel();
  }

  // https://stackoverflow.com/a/5606132
  [DllImport("user32.dll")]
  static extern bool HideCaret( IntPtr hWnd );
  void OnGotFocus( object sender, EventArgs args ) {
    HideCaret( this.Handle );
  }
}