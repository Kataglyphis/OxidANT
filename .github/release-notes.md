## Which file do I need?

**OxidANT**, the command line with its camera and inference tools:

| System | Download |
| --- | --- |
| Windows, most computers | [Installer (MSI)](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/kataglyphis_cli-{version}-x64.msi) |
| Windows on ARM | [Installer (MSI)](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/kataglyphis_cli-{version}-arm64.msi) |
| Debian, Ubuntu | [x64](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/oxidant_{version}_amd64.deb), [ARM](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/oxidant_{version}_arm64.deb) (`.deb`) |
| Any other Linux | [x64](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/oxidant-{version}-x86_64.AppImage), [ARM](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/oxidant-{version}-aarch64.AppImage) (AppImage) |

- **You have an NVIDIA or AMD graphics card?** The files with `nvidia` or `amd` in the name run the detection on it:
  [what they need](https://github.com/Kataglyphis/OxidANT/blob/v{version}/docs/packaging.md).
- **Every other format, and the first start:**
  [running OxidANT](https://github.com/Kataglyphis/OxidANT/blob/v{version}/docs/running.md).
- **Windows warns about an unknown publisher?** Windows does not know the project's signature. Choose *More info*, then
  *Run anyway*.
- [`SHA256SUMS`](https://github.com/Kataglyphis/OxidANT/releases/download/v{version}/SHA256SUMS) lists the checksum
  of every file.

