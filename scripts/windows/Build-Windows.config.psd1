@{
  Build = @{
    WorkspaceRootEnv = 'WORKSPACE_PATH'
    LogDir = 'logs/windows'

    CargoTargetDir = 'target'

    # The GUI pipeline's by-name elements plus autovideosrc's fallbacks; GSTREAMER_PLUGIN_DIR overrides the dir.
    GStreamerPluginDir = 'C:\runtime\lib\gstreamer-1.0'
    GStreamerPlugins = @('gstcoreelements', 'gstapp', 'gstvideoconvertscale', 'gstmediafoundation', 'gstautodetect', 'gstwinks', 'gstvideotestsrc')
    # Staged beside the tests only: ObservANT's capture always has a videoflip, and its image source a multifilesrc and jpegdec.
    TestGStreamerPlugins = @('gstvideofilter', 'gstmultifile', 'gstjpeg')
  }

  Msix = @{
    PackageName = 'Kataglyphis.OxidANT'
    Publisher = 'CN=Kataglyphis'
    PublisherDisplayName = 'Kataglyphis'
    DisplayName = 'OxidANT'
    Description = 'The OxidANT CLI: file tools, the wgpu camera GUI with ONNX inference, and resource monitoring.'
    MinVersion = '10.0.19041.0'
    ManifestTemplate = 'packaging/msix/AppxManifest.template.xml'
    Binary = 'kataglyphis_cli'
  }

  Msi = @{
    # Enable/disable MSI packaging
    Enabled = $true
    # Product name shown in installer
    ProductName = 'OxidANT'
    # Manufacturer name
    Manufacturer = 'Kataglyphis'
    # Windows and the setup find an installed MSI by this code, so it never changes
    UpgradeCode = 'E8B9F4A1-2C3D-4E5F-A6B7-8C9D0E1F2A3B'
    # Output filename pattern (version will be appended)
    OutputName = 'kataglyphis_cli'
  }
}
