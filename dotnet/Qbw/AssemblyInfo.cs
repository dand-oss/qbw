using System.Runtime.InteropServices;

// The runtime finds the native reader among the application's own native
// assets (the package's runtimes folder) before these paths; never search the
// working directory or PATH for it.
[assembly: DefaultDllImportSearchPaths(DllImportSearchPath.SafeDirectories)]
