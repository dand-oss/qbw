# Qbw for .NET

Reads QuickBooks Desktop (`.qbw`) company files in-process through the [qbw](https://github.com/2xf-org/qbw)
Rust reader. Nothing needs QuickBooks, ODBC or a password.

```csharp
using var file = QbwFile.Open("company.qbw");
QbwCompanyInfo company = file.Company();
IReadOnlyList<QbwAccount> accounts = file.Accounts();
IReadOnlyList<QbwTransaction> ledger = file.Ledger();
```

A file that cannot be read in full throws `QbwException`; no dataset is ever returned with rows missing.
The reader does not read the `.tlg` transaction log, so copy a file while QuickBooks has it closed.
