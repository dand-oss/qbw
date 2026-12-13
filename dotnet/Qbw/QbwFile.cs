namespace Qbw;

using System;
using System.Collections.Generic;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization.Metadata;
using Qbw.Native;

/// <summary>A QuickBooks Desktop company file, open for reading.</summary>
public sealed class QbwFile : IDisposable
{
    private const int Ok = 0;
    private const int Panicked = 2;

    private readonly QbwCompanyHandle company;

    private QbwFile(QbwCompanyHandle company) => this.company = company;

    /// <summary>Opens the company file at <paramref name="path"/>.</summary>
    /// <param name="path">The path of the <c>.qbw</c> file.</param>
    /// <returns>The open file.</returns>
    /// <exception cref="QbwException">The file cannot be opened.</exception>
    public static QbwFile Open(string path)
    {
        ArgumentException.ThrowIfNullOrEmpty(path);
        byte[] bytes = Encoding.UTF8.GetBytes(path);
        var handle = new QbwCompanyHandle();
        try
        {
            unsafe
            {
                void* opened = null;
                QbwBuffer error = default;
                int status;
                fixed (byte* start = bytes)
                {
                    status = NativeMethods.qbw_open(start, (nuint)bytes.Length, &opened, &error);
                }

                if (status != Ok)
                {
                    throw Failure(status, error);
                }

                handle.Adopt((IntPtr)opened);
            }

            return new QbwFile(handle);
        }
        catch
        {
            handle.Dispose();
            throw;
        }
    }

    /// <summary>Gets who the company is and which QuickBooks wrote the file.</summary>
    /// <returns>The company.</returns>
    public QbwCompanyInfo Company() => Read("company", QbwJsonContext.Default.QbwCompanyInfo);

    /// <summary>Gets the chart of accounts.</summary>
    /// <returns>The accounts, in QuickBooks list order.</returns>
    public IReadOnlyList<QbwAccount> Accounts() => Read("accounts", QbwJsonContext.Default.IReadOnlyListQbwAccount);

    /// <summary>Gets the classes.</summary>
    /// <returns>The classes.</returns>
    public IReadOnlyList<QbwClass> Classes() => Read("classes", QbwJsonContext.Default.IReadOnlyListQbwClass);

    /// <summary>Gets the customers, vendors, employees and other names.</summary>
    /// <returns>The names.</returns>
    public IReadOnlyList<QbwName> Names() => Read("names", QbwJsonContext.Default.IReadOnlyListQbwName);

    /// <summary>Gets every transaction that posts, with its postings.</summary>
    /// <returns>The transactions, ordered by id.</returns>
    public IReadOnlyList<QbwTransaction> Ledger() => Read("ledger", QbwJsonContext.Default.IReadOnlyListQbwTransaction);

    /// <summary>Gets a dataset as the JSON the native reader writes.</summary>
    /// <param name="dataset">The name of the dataset.</param>
    /// <returns>The JSON text.</returns>
    /// <exception cref="QbwException">The dataset cannot be read in full.</exception>
    public string ReadJson(string dataset)
    {
        ArgumentException.ThrowIfNullOrEmpty(dataset);
        ObjectDisposedException.ThrowIf(company.IsClosed, this);
        byte[] name = Encoding.UTF8.GetBytes(dataset);
        bool added = false;
        company.DangerousAddRef(ref added);
        try
        {
            unsafe
            {
                QbwBuffer json = default;
                QbwBuffer error = default;
                int status;
                fixed (byte* start = name)
                {
                    status = NativeMethods.qbw_dataset((void*)company.DangerousGetHandle(), start, (nuint)name.Length, &json, &error);
                }

                if (status != Ok)
                {
                    throw Failure(status, error);
                }

                return Take(json);
            }
        }
        finally
        {
            if (added)
            {
                company.DangerousRelease();
            }
        }
    }

    /// <inheritdoc/>
    public void Dispose() => company.Dispose();

    private static QbwException Failure(int status, QbwBuffer error)
    {
        string message = Take(error);
        return status == Panicked
            ? new QbwException("The qbw reader panicked: " + message)
            : new QbwException(message);
    }

    private static unsafe string Take(QbwBuffer buffer)
    {
        try
        {
            return buffer.ptr == null ? string.Empty : Encoding.UTF8.GetString(buffer.ptr, checked((int)buffer.len));
        }
        finally
        {
            NativeMethods.qbw_buffer_free(buffer);
        }
    }

    private T Read<T>(string dataset, JsonTypeInfo<T> type)
    {
        string json = ReadJson(dataset);
        return JsonSerializer.Deserialize(json, type)
            ?? throw new QbwException("The qbw reader wrote no " + dataset + ".");
    }
}
