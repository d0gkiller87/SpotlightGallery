namespace SpotlightGallery {
  partial class Form1 {
    /// <summary>
    /// Required designer variable.
    /// </summary>
    private System.ComponentModel.IContainer components = null;

    /// <summary>
    /// Clean up any resources being used.
    /// </summary>
    /// <param name="disposing">true if managed resources should be disposed; otherwise, false.</param>
    protected override void Dispose( bool disposing ) {
      if ( disposing && ( components != null ) ) {
        components.Dispose();
      }
      base.Dispose( disposing );
    }

    #region Windows Form Designer generated code

    /// <summary>
    /// Required method for Designer support - do not modify
    /// the contents of this method with the code editor.
    /// </summary>
    private void InitializeComponent() {
      System.ComponentModel.ComponentResourceManager resources = new System.ComponentModel.ComponentResourceManager(typeof(Form1));
      this.imagePanel = new System.Windows.Forms.FlowLayoutPanel();
      this.saveFileDialog = new System.Windows.Forms.SaveFileDialog();
      this.SuspendLayout();
      // 
      // imagePanel
      // 
      this.imagePanel.Anchor = ((System.Windows.Forms.AnchorStyles)((((System.Windows.Forms.AnchorStyles.Top | System.Windows.Forms.AnchorStyles.Bottom) 
            | System.Windows.Forms.AnchorStyles.Left) 
            | System.Windows.Forms.AnchorStyles.Right)));
      this.imagePanel.AutoScroll = true;
      this.imagePanel.BackColor = System.Drawing.Color.White;
      this.imagePanel.Location = new System.Drawing.Point(18, 18);
      this.imagePanel.Margin = new System.Windows.Forms.Padding(4, 4, 4, 4);
      this.imagePanel.Name = "imagePanel";
      this.imagePanel.Size = new System.Drawing.Size(1164, 639);
      this.imagePanel.TabIndex = 1;
      // 
      // saveFileDialog
      // 
      this.saveFileDialog.CheckPathExists = false;
      this.saveFileDialog.DefaultExt = "jpg";
      this.saveFileDialog.Filter = "JPEG Files|*.jpg;*.jpeg|All Files|*";
      this.saveFileDialog.RestoreDirectory = true;
      this.saveFileDialog.Title = "Save image to...";
      // 
      // Form1
      // 
      this.AutoScaleDimensions = new System.Drawing.SizeF(6F, 13F);
      this.AutoScaleMode = System.Windows.Forms.AutoScaleMode.Font;
      this.ClientSize = new System.Drawing.Size(1200, 675);
      this.Controls.Add(this.imagePanel);
      this.Icon = ((System.Drawing.Icon)(resources.GetObject("$this.Icon")));
      this.Margin = new System.Windows.Forms.Padding(4, 4, 4, 4);
      this.Name = "Form1";
      this.Text = "SpotlightGallery v0.3";
      this.Load += new System.EventHandler(this.Form1_Load);
      this.ResumeLayout(false);

    }

    #endregion

    private System.Windows.Forms.FlowLayoutPanel imagePanel;
    private System.Windows.Forms.SaveFileDialog saveFileDialog;
  }
}

