# releasaurus-updater

Manifest updates for [Releasaurus](https://releasaurus.rgon.io). It writes new
versions into the manifest and lock files of Go, Helm, Java, Node, PHP,
Python, Ruby, and Rust packages.

To use it:

1. Implement `FileLoader` from `releasaurus-types` to supply file
   contents.
2. Build an `UpdaterPackage` for each package, and set its
   `manifest_targets` from `UpdateManager::manifest_targets`. Without
   them, no manifests are updated.
3. Call `UpdateManager::get_file_changes_for_packages`. It returns the
   changed files and leaves writing them to you.
