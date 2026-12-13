namespace Qbw;

using System;
using System.Runtime.InteropServices;
using Qbw.Native;

/// <summary>Owns an open company of the native reader and closes it once.</summary>
internal sealed class QbwCompanyHandle : SafeHandle
{
    /// <summary>Initializes a new instance of the <see cref="QbwCompanyHandle"/> class.</summary>
    public QbwCompanyHandle()
        : base(IntPtr.Zero, ownsHandle: true)
    {
    }

    /// <inheritdoc/>
    public override bool IsInvalid => handle == IntPtr.Zero;

    /// <summary>Takes ownership of a handle returned by the native reader.</summary>
    /// <param name="opened">The handle.</param>
    internal void Adopt(IntPtr opened) => SetHandle(opened);

    /// <inheritdoc/>
    protected override bool ReleaseHandle()
    {
        unsafe
        {
            NativeMethods.qbw_close((void*)handle);
        }

        return true;
    }
}
