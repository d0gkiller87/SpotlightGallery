using System;
using System.Drawing;
using System.Windows.Forms;

// https://stackoverflow.com/a/9509195/9182265
public class GrowLabel : Label {
  private bool mGrowing;
  public GrowLabel() {
    this.AutoSize = false;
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
}