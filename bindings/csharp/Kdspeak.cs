using System.Runtime.InteropServices;
using System.Text;

namespace Kdspeak;

/// <summary>Loads a local KDSpeak voice and returns WAV bytes. Handles are disposed after use.</summary>
public sealed class Engine : IDisposable
{
    private IntPtr _handle;

    public Engine(string modelPath, string configPath)
    {
        var model = File.ReadAllBytes(modelPath);
        var config = File.ReadAllText(configPath, Encoding.UTF8);
        _handle = Native.kdspeak_new(model, (UIntPtr)model.Length, config);
        if (_handle == IntPtr.Zero)
        {
            throw new InvalidOperationException("could not load the voice");
        }
    }

    public byte[] Speak(string text)
    {
        ObjectDisposedException.ThrowIf(_handle == IntPtr.Zero, this);
        var status = Native.kdspeak_synthesize(_handle, text, out var wav, out var wavLen);
        if (status != 0)
        {
            var error = Marshal.PtrToStringUTF8(Native.kdspeak_last_error(_handle));
            throw new InvalidOperationException(string.IsNullOrEmpty(error) ? "synthesis failed" : error);
        }
        try
        {
            var bytes = new byte[(int)wavLen];
            Marshal.Copy(wav, bytes, 0, bytes.Length);
            return bytes;
        }
        finally
        {
            Native.kdspeak_free_bytes(wav, wavLen);
        }
    }

    public void Dispose()
    {
        if (_handle != IntPtr.Zero)
        {
            Native.kdspeak_free(_handle);
            _handle = IntPtr.Zero;
        }
        GC.SuppressFinalize(this);
    }

    ~Engine() => Dispose();

    private static class Native
    {
        private const string Lib = "kdspeak";

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        public static extern IntPtr kdspeak_new(
            byte[] model,
            UIntPtr modelLen,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string config);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        public static extern void kdspeak_free(IntPtr handle);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        public static extern IntPtr kdspeak_last_error(IntPtr handle);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        public static extern int kdspeak_synthesize(
            IntPtr handle,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string text,
            out IntPtr wav,
            out UIntPtr wavLen);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        public static extern void kdspeak_free_bytes(IntPtr wav, UIntPtr wavLen);
    }
}
