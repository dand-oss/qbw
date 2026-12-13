namespace Qbw;

using System;

/// <summary>A company file could not be read, or not in full.</summary>
public sealed class QbwException : Exception
{
    /// <summary>Initializes a new instance of the <see cref="QbwException"/> class.</summary>
    public QbwException()
    {
    }

    /// <summary>Initializes a new instance of the <see cref="QbwException"/> class.</summary>
    /// <param name="message">Why the file could not be read.</param>
    public QbwException(string message)
        : base(message)
    {
    }

    /// <summary>Initializes a new instance of the <see cref="QbwException"/> class.</summary>
    /// <param name="message">Why the file could not be read.</param>
    /// <param name="innerException">The failure that caused it.</param>
    public QbwException(string message, Exception innerException)
        : base(message, innerException)
    {
    }
}
