using System;
using System.IO;
using System.Drawing;
using System.Diagnostics;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using Microsoft.Win32;

using Newtonsoft.Json.Linq;
using System.Collections.Generic;

namespace SpotlightGallery {
  struct ImageInfo {
    public string location;
    public string author;
  }

  public partial class Form1 : Form {
    // Desktop
    static string desktopPicBase = Environment.ExpandEnvironmentVariables(
      @"%USERPROFILE%\AppData\Local\Packages\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\"
    );
    static string desktopPicPath = desktopPicBase + @"LocalCache\Microsoft\IrisService\";
    // Lock Screen
    static string lockScreenPicBase = Environment.ExpandEnvironmentVariables(
      @"%USERPROFILE%\AppData\Local\Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\"
    );
    static string lockScreenPicPath = lockScreenPicBase + @"LocalState\Assets\";
    static string lockScreenPicInfo = lockScreenPicBase + @"LocalState\TargetedContentCache\";

    ContextMenuStrip contextMenu = new ContextMenuStrip();

    public Form1() {
      InitializeComponent();
      AutoScaleMode = AutoScaleMode.None;

      contextMenu.Items.Add(
        "Save as...", null,
        onClick: ( object sender, EventArgs e ) => {
          DialogResult result = saveFileDialog.ShowDialog();
          if ( result == DialogResult.OK ) {
            File.Copy( ( string ) contextMenu.Tag, saveFileDialog.FileName, true );
          }
        }
      );

      contextMenu.Items.Add(
        "Open file location", null,
        onClick: ( object sender, EventArgs e ) => {
          OpenFileExplorerToImage( ( string ) contextMenu.Tag );
        }
      );
    }

    const int SW_SHOWNORMAL = 1;
    [DllImport( "shell32.dll", CharSet = CharSet.Auto )]
    public static extern IntPtr ShellExecute(
        IntPtr hwnd,         // Handle to the parent window (null for no parent)
        string lpOperation,  // Operation to perform (e.g., "open", "print", etc.)
        string lpFile,       // The file to open
        string lpParameters, // Parameters (optional, can be null)
        string lpDirectory,  // Initial directory (optional, can be null)
        int nShowCmd         // How to display the window (e.g., SW_SHOWNORMAL)
    );

    void OpenFile( string path ) {
      ShellExecute( IntPtr.Zero, "open", path, null, null, SW_SHOWNORMAL );
    }

    void OpenFileExplorerToImage( string fullPath ) {
      Process.Start( "explorer.exe", $"/select, \"{ fullPath }\"" );
    }

    void DrawImages( Dictionary<string, ImageInfo> imageInfoTable, int imageWidth = 300, string tag = "" ) {
      foreach ( string picturePath in imageInfoTable.Keys ) {
        ImageInfo imageInfo = imageInfoTable[picturePath];
        Image image = Image.FromFile( picturePath );
        Bitmap picture = new Bitmap( image );

        double scale = ( double ) picture.Width / picture.Height;
        if ( scale != 16.0 / 9.0 ) continue;

        int newHeight = ( int ) Math.Floor( imageWidth / scale );
        PictureBox pictureBox = new PictureBox {
          Image = picture,
          SizeMode = PictureBoxSizeMode.StretchImage,
          ClientSize = new Size( imageWidth, newHeight )
        };

        pictureBox.MouseClick += ( object sender, MouseEventArgs e ) => {
          if ( e.Button == MouseButtons.Right ) {
            saveFileDialog.FileName = Path.GetFileName( picturePath );
            contextMenu.Tag = picturePath;
            contextMenu.Show( pictureBox, e.Location );
          }
        };

        pictureBox.MouseDoubleClick += ( object sender, MouseEventArgs e ) => {
          OpenFile( picturePath );
        };

        TableLayoutPanel panel = new TableLayoutPanel {
          AutoSize = true,
          AutoSizeMode = AutoSizeMode.GrowAndShrink,
          MaximumSize = new Size( imageWidth, 0 ),
          Margin = Padding.Empty,
          RowCount = 2, ColumnCount = 1,
        };

        string pictureSize = $"{ image.Width } x { image.Height }";
        string pictureDate = File.GetCreationTime( picturePath ).ToString( "yyyy/MM/dd" );
        string description = $"{ tag }; { pictureSize } - { pictureDate }";
        if ( !String.IsNullOrEmpty( imageInfo.location ) ) description += $"\r\n📌 { imageInfo.location }";
        if ( !String.IsNullOrEmpty( imageInfo.author ) ) description += $"\r\n{ imageInfo.author.Replace( " / ", ", " ) }";

        GrowTextbox label = new GrowTextbox {
          Text = description,
          TextAlign = HorizontalAlignment.Center,
          Anchor = AnchorStyles.None,
          ClientSize = new Size( imageWidth, 0 ),
          ReadOnly = true,
          Multiline = true,
          BorderStyle = BorderStyle.None,
          BackColor = Color.PapayaWhip,
          TabStop = false
        };
        label.Font = new Font( "Consolas", label.Font.Size, FontStyle.Regular );

        panel.Controls.Add( pictureBox );
        panel.Controls.Add( label );

        imagePanel.Controls.Add( panel );
      }
    }

    void populateLockScreenInfo_TargetedContentCache( Dictionary<string, ImageInfo> lockScreenInfoTable ) {
      try {
        if ( Directory.Exists( lockScreenPicInfo ) ) {
          string[] lockScreenInfos = Directory.GetFiles( lockScreenPicInfo, "*.*", SearchOption.AllDirectories );

          foreach ( string picInfo in lockScreenInfos ) {
            JObject decoded = JObject.Parse( File.ReadAllText( picInfo ) );
            if ( ( string ) decoded?["name"] != "LockScreen" ) continue;
            string imagePath = ( string ) decoded?["properties"]?["landscapeImage"]?["image"];
            if ( String.IsNullOrEmpty( imagePath ) ) continue;
            if ( decoded?["items"] == null ) continue;
        
            foreach ( JObject item in decoded["items"] ) {
              if ( item?["entityId"] == null ) continue;
              string description = ( string ) item?["properties"]?["description"]?["text"];
              string author = ( string ) item?["properties"]?["copyright"]?["text"];
              lockScreenInfoTable[imagePath.ToLower()] = new ImageInfo {
                location = description,
                author = author
              };
              break;
            }
          }
        }
      } catch {
      }
    }

    void populateLockScreenInfo_Assets( Dictionary<string, ImageInfo> lockScreenInfoTable ) {
      try {
        if ( Directory.Exists( lockScreenPicPath ) ) {
          string[] lockScreenPics = Directory.GetFiles( lockScreenPicPath, "*.*", SearchOption.AllDirectories );
          foreach ( string lockScreenPic in lockScreenPics ) {
            string newPath = lockScreenPic.ToLower();
            if ( lockScreenInfoTable.ContainsKey( newPath ) ) continue;
            lockScreenInfoTable[newPath] = new ImageInfo {};
          }
        }
      } catch {
      }
    }
        
    object ReadRegistryValue( RegistryKey rootKey, string path, string variableName ) {
      using ( RegistryKey subKey = rootKey.OpenSubKey( path ) ) {
        if ( subKey == null ) return null;
        return subKey.GetValue( variableName );
      }
    }

    void populateDesktopPicInfo_Regisry( Dictionary<string, ImageInfo> desktopInfoTable ) {
      try {
        string desktopPicInfo = ( string ) ReadRegistryValue( Registry.CurrentUser, @"Software\Microsoft\Windows\CurrentVersion\DesktopSpotlight\Creatives", "Creatives" );
        JArray desktopPicInfoParsed = JArray.Parse( desktopPicInfo );

        foreach ( JObject item in desktopPicInfoParsed ) {
          string imagePath = ( string ) item?["ad"]?["landscapeImage"]?["asset"];
          if ( imagePath == null ) continue;
          string info = ( string ) item?["ad"]?["iconHoverText"];
          if ( !String.IsNullOrEmpty( info ) ) {
            info = info.Split( '\n' )[0];
          }
          string author = ( string ) item?["ad"]?["copyright"];
          desktopInfoTable[imagePath.ToLower()] = new ImageInfo {
            location = info,
            author = author
          };
        }
      } catch {
      }
    }
    
    void populateDesktopPicInfo_IrisService( Dictionary<string, ImageInfo> desktopInfoTable ) {
      try {
        if ( Directory.Exists( desktopPicPath ) ) {
          string[] desktopPics = Directory.GetFiles( desktopPicPath , "*.*", SearchOption.AllDirectories );
          foreach ( string desktopPic in desktopPics ) {
            string newPath = desktopPic.ToLower();
            if ( desktopInfoTable.ContainsKey( newPath ) ) continue;
            desktopInfoTable[newPath] = new ImageInfo {};
          }
        }
      } catch {
      }
    }

    private void Form1_Load( object sender, EventArgs e ) {
      Dictionary<string, ImageInfo> lockScreenInfoTable = new Dictionary<string, ImageInfo>();
      populateLockScreenInfo_TargetedContentCache( lockScreenInfoTable );
      populateLockScreenInfo_Assets( lockScreenInfoTable );
      DrawImages( lockScreenInfoTable, tag: "Lock Screen", imageWidth: 400 );

      Dictionary<string, ImageInfo> desktopInfoTable = new Dictionary<string, ImageInfo>();
      populateDesktopPicInfo_Regisry( desktopInfoTable );
      populateDesktopPicInfo_IrisService( desktopInfoTable );
      DrawImages( desktopInfoTable, tag: "Desktop", imageWidth: 400 );

      // Black magic to resize everything to their perfect sizes
      this.Size = new Size( 424 * 4, 0 );
      imagePanel.MinimumSize = new Size( imagePanel.Size.Width, 0 );
      imagePanel.MaximumSize = new Size( imagePanel.Size.Width, 0 );

      this.ClientSize = new Size(
        this.ClientSize.Width,
        imagePanel.PreferredSize.Height
      );

      imagePanel.MinimumSize = Size.Empty;
      imagePanel.MaximumSize = Size.Empty;
      this.Size = new Size( this.Size.Width - 34, this.Size.Height + 22 );
    }
  }
}
