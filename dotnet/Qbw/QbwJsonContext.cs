namespace Qbw;

using System.Collections.Generic;
using System.Text.Json.Serialization;

/// <summary>The source-generated JSON contract of the native reader's datasets.</summary>
[JsonSourceGenerationOptions(PropertyNamingPolicy = JsonKnownNamingPolicy.SnakeCaseLower, RespectNullableAnnotations = true, RespectRequiredConstructorParameters = true)]
[JsonSerializable(typeof(QbwCompanyInfo))]
[JsonSerializable(typeof(IReadOnlyList<QbwAccount>))]
[JsonSerializable(typeof(IReadOnlyList<QbwClass>))]
[JsonSerializable(typeof(IReadOnlyList<QbwName>))]
[JsonSerializable(typeof(IReadOnlyList<QbwTransaction>))]
internal sealed partial class QbwJsonContext : JsonSerializerContext;
