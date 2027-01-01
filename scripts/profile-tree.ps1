param([Parameter(Mandatory)][string]$Control)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class XenTree {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct Entry {
        public uint Size, Usage, Pid;
        public UIntPtr Heap;
        public uint Module, Threads, Parent;
        public int Priority;
        public uint Flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string Exe;
    }
    [DllImport("kernel32.dll")] private static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint pid);
    [DllImport("kernel32.dll", ExactSpelling = true)] private static extern bool Process32FirstW(IntPtr handle, ref Entry entry);
    [DllImport("kernel32.dll", ExactSpelling = true)] private static extern bool Process32NextW(IntPtr handle, ref Entry entry);
    [DllImport("kernel32.dll")] private static extern bool CloseHandle(IntPtr handle);
    public static uint[] Read(uint root) {
        IntPtr snapshot = CreateToolhelp32Snapshot(2, 0);
        if (snapshot == new IntPtr(-1)) throw new InvalidOperationException("Could not sample process tree.");
        try {
            Entry entry = new Entry();
            entry.Size = (uint)Marshal.SizeOf(typeof(Entry));
            Dictionary<uint, uint> parents = new Dictionary<uint, uint>();
            if (Process32FirstW(snapshot, ref entry)) {
                do { parents[entry.Pid] = entry.Parent; } while (Process32NextW(snapshot, ref entry));
            }
            HashSet<uint> tree = new HashSet<uint>() { root };
            bool changed;
            do {
                changed = false;
                foreach (var item in parents)
                    if (tree.Contains(item.Value) && tree.Add(item.Key)) changed = true;
            } while (changed);
            uint[] result = new uint[tree.Count];
            tree.CopyTo(result);
            return result;
        } finally { CloseHandle(snapshot); }
    }
}
'@
while ($true) {
    try { $marker = [IO.File]::ReadAllText($Control) } catch [IO.IOException] { $marker = '' }
    if ($marker -eq 'stop') { break }
    if ($marker -match '^([^|]+)\|([0-9]+)$') {
        $stage = $Matches[1]
        $rootId = [uint32]$Matches[2]
        $processes = @(
            foreach ($processId in [XenTree]::Read($rootId)) {
                try {
                    $process = Get-Process -Id $processId -ErrorAction Stop
                    try {
                        @{ pid = $process.Id; name = $process.ProcessName; cpu = $process.TotalProcessorTime.TotalMilliseconds;
                           ws = $process.WorkingSet64; private = $process.PrivateMemorySize64;
                           studioWorker = $process.Path -match '[\\/]studio-worker-v1[\\/]' }
                    } finally { $process.Dispose() }
                } catch [Microsoft.PowerShell.Commands.ProcessCommandException] {}
                catch [InvalidOperationException] {}
            }
        )
        @{ stage = $stage; timestamp = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); processes = $processes } |
            ConvertTo-Json -Depth 4 -Compress
    }
    Start-Sleep -Milliseconds 200
}
