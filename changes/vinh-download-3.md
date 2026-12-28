### Fixed

- **macOS: Safari keeps the extension** ([#206](https://github.com/anefzaoui/misterdownloadmanager/issues/206)):
  a build signed with a developer's certificate is listed in Safari's settings like any other
  extension, without "Allow unsigned extensions". With the original app installed too, the other
  browsers now send their downloads to this one.
