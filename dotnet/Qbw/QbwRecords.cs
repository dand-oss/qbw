namespace Qbw;

using System.Collections.Generic;

/// <summary>Who the company is and which QuickBooks wrote the file.</summary>
/// <param name="Name">What the company calls itself.</param>
/// <param name="Year">The year in the product's name, such as 2024.</param>
/// <param name="Update">The number of the update.</param>
/// <param name="Edition">The code of the edition, as the file keeps it.</param>
public sealed record QbwCompanyInfo(string Name, int? Year, int? Update, string? Edition);

/// <summary>An account of the chart of accounts.</summary>
/// <param name="Id">The number the file knows it by.</param>
/// <param name="ListId">Its QuickBooks ListID; null when the file does not keep when it was made.</param>
/// <param name="Name">Its own name.</param>
/// <param name="FullName">Its name with those of the accounts above it, joined by colons.</param>
/// <param name="ParentId">The account it is a sub-account of.</param>
/// <param name="Number">Its account number.</param>
/// <param name="AccountType">Its type, as QuickBooks names it.</param>
/// <param name="CurrencyId">The currency it is kept in.</param>
/// <param name="IsActive">Whether it can be used in new transactions.</param>
public sealed record QbwAccount(
    long Id,
    string? ListId,
    string Name,
    string FullName,
    long? ParentId,
    string? Number,
    string AccountType,
    long CurrencyId,
    bool IsActive);

/// <summary>A class.</summary>
/// <param name="Id">The number the file knows it by.</param>
/// <param name="ListId">Its QuickBooks ListID; null when the file does not keep when it was made.</param>
/// <param name="FullName">Its full name.</param>
/// <param name="ParentId">The class it is under.</param>
/// <param name="IsActive">Whether it can be used in new transactions.</param>
public sealed record QbwClass(long Id, string? ListId, string FullName, long? ParentId, bool IsActive);

/// <summary>A customer, vendor, employee or other name.</summary>
/// <param name="Id">The number the file knows it by.</param>
/// <param name="ListId">Its QuickBooks ListID, where the file keeps one.</param>
/// <param name="Kind"><c>customer</c>, <c>vendor</c>, <c>employee</c> or <c>other</c>.</param>
/// <param name="FullName">Its full name.</param>
/// <param name="IsActive">Whether it can be used in new transactions.</param>
public sealed record QbwName(long Id, string? ListId, string Kind, string FullName, bool IsActive);

/// <summary>A transaction that posts to the ledger.</summary>
/// <param name="Id">The number the file knows it by.</param>
/// <param name="TxnId">Its QuickBooks TxnID; null when the file does not keep when it was made.</param>
/// <param name="Kind">Its kind, as QuickBooks names it, such as <c>Bill Pmt -Check</c>.</param>
/// <param name="KindCode">The code of its kind, as the file stores it.</param>
/// <param name="Date">Its date, as <c>yyyy-MM-dd</c>.</param>
/// <param name="Number">Its number or reference.</param>
/// <param name="NameId">Who it is with.</param>
/// <param name="Postings">What it posts.</param>
public sealed record QbwTransaction(
    long Id,
    string? TxnId,
    string Kind,
    long KindCode,
    string Date,
    string? Number,
    long? NameId,
    IReadOnlyList<QbwPosting> Postings);

/// <summary>What a transaction posts to one account.</summary>
/// <param name="LineId">The line it comes from.</param>
/// <param name="Source"><c>own_line</c>, <c>line</c>, <c>stock_value</c>, <c>cost_of_goods_sold</c> or <c>other_stock</c>.</param>
/// <param name="AccountId">The account.</param>
/// <param name="HomeAmount">The amount in the company's currency, positive for a debit, as an exact decimal.</param>
/// <param name="Amount">The amount in the account's currency, as an exact decimal.</param>
/// <param name="LineRole">The role of the line, such as <c>Item</c> or <c>Exchange difference</c>.</param>
/// <param name="LineNameId">The name on the line itself.</param>
/// <param name="ClassId">The class of the line.</param>
/// <param name="CustomerId">The customer or job.</param>
/// <param name="VendorId">The vendor; for sales tax, the agency.</param>
/// <param name="ItemId">The item.</param>
public sealed record QbwPosting(
    long LineId,
    string Source,
    long AccountId,
    string HomeAmount,
    string Amount,
    string? LineRole,
    long? LineNameId,
    long? ClassId,
    long? CustomerId,
    long? VendorId,
    long? ItemId);
